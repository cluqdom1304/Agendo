use std::sync::Mutex;

use chrono::FixedOffset;

use super::*;
use crate::{
    error::AppError,
    repo::{model::NewTask, reminders::NewReminder, tasks},
    state::test_state,
};

#[derive(Default)]
struct FakeNotifier {
    shown: Mutex<Vec<Notification>>,
    failures_left: Mutex<u32>,
}

impl FakeNotifier {
    fn failing(times: u32) -> Self {
        Self {
            shown: Mutex::default(),
            failures_left: Mutex::new(times),
        }
    }
    fn titles(&self) -> Vec<String> {
        self.shown
            .lock()
            .expect("lock")
            .iter()
            .map(|n| n.title.clone())
            .collect()
    }
}

impl Notifier for FakeNotifier {
    fn show(&self, notification: &Notification) -> Result<(), AppError> {
        let mut left = self.failures_left.lock().expect("lock");
        if *left > 0 {
            *left -= 1;
            return Err(AppError::Notify("sin servicio".into()));
        }
        self.shown.lock().expect("lock").push(notification.clone());
        Ok(())
    }
}

#[derive(Default)]
struct FakeSink(Mutex<Vec<Fired>>);

impl FiredSink for FakeSink {
    fn fired(&self, fired: &Fired) {
        self.0.lock().expect("lock").push(fired.clone());
    }
}

fn add_task(state: &AppState, id: &str, title: &str) {
    let now = state.clock.now_string();
    state
        .db
        .write(|tx| {
            Ok(tasks::create(
                tx,
                &NewTask {
                    id: id.into(),
                    title: title.into(),
                    now,
                    ..NewTask::default()
                },
            )?)
        })
        .expect("task");
}

fn add_reminder(state: &AppState, id: &str, task: &str, notify_at: &str) {
    let now = state.clock.now_string();
    state
        .db
        .write(|tx| {
            Ok(reminders::replace_unsent(
                tx,
                task,
                &[NewReminder {
                    id: id.into(),
                    notify_at: notify_at.into(),
                    offset_minutes: None,
                    repeat: None,
                }],
                &now,
            )?)
        })
        .expect("reminder");
}

fn is_sent(state: &AppState, id: &str) -> bool {
    state
        .db
        .read(|conn| {
            Ok(
                conn.query_row("SELECT is_sent FROM reminders WHERE id = ?1", [id], |r| {
                    r.get(0)
                })?,
            )
        })
        .expect("row")
}

fn wait_seconds(engine: &Engine, state: &AppState) -> u64 {
    engine.wait(state).expect("wait").as_secs()
}

#[test]
fn fires_exactly_when_the_time_comes_and_only_once() {
    let (state, clock) = test_state();
    let (notifier, sink) = (FakeNotifier::default(), FakeSink::default());
    add_task(&state, "t1", "Entregar informe");
    add_reminder(&state, "r1", "t1", "2026-03-10T10:30:00Z");
    let mut engine = Engine::default();

    clock.advance(Duration::minutes(29) + Duration::seconds(59));
    assert!(
        engine
            .tick(&state, &notifier, &sink)
            .expect("tick")
            .fired
            .is_empty()
    );

    clock.advance(Duration::seconds(1));
    let report = engine.tick(&state, &notifier, &sink).expect("tick");
    assert_eq!(report.fired, ["r1"]);
    assert_eq!(notifier.titles(), ["Entregar informe"]);
    assert!(is_sent(&state, "r1"));

    clock.advance(Duration::hours(1));
    assert!(
        engine
            .tick(&state, &notifier, &sink)
            .expect("tick")
            .fired
            .is_empty()
    );
    assert_eq!(notifier.titles().len(), 1);
    assert_eq!(
        *sink.0.lock().expect("lock"),
        [Fired {
            task_id: Some("t1".into()),
            note_id: None,
            event_id: None,
            reminder_id: "r1".into()
        }]
    );
}

#[test]
fn a_failed_notification_is_rolled_back_and_retried_with_backoff() {
    let (state, clock) = test_state();
    let (notifier, sink) = (FakeNotifier::failing(2), FakeSink::default());
    add_task(&state, "t1", "A");
    add_reminder(&state, "r1", "t1", "2026-03-10T10:00:00Z");
    let mut engine = Engine::default();

    let first = engine.tick(&state, &notifier, &sink).expect("tick");
    assert_eq!(first.failed, ["r1"]);
    assert!(!is_sent(&state, "r1"), "the mark is rolled back");
    assert!(sink.0.lock().expect("lock").is_empty());
    assert_eq!(wait_seconds(&engine, &state), 30);

    clock.advance(Duration::seconds(29));
    let early = engine.tick(&state, &notifier, &sink).expect("tick");
    assert_eq!(
        early,
        TickReport::default(),
        "no retry before the backoff ends"
    );

    clock.advance(Duration::seconds(1));
    assert_eq!(
        engine.tick(&state, &notifier, &sink).expect("tick").failed,
        ["r1"]
    );
    assert_eq!(wait_seconds(&engine, &state), 60);

    clock.advance(Duration::seconds(60));
    let done = engine.tick(&state, &notifier, &sink).expect("tick");
    assert_eq!(done.fired, ["r1"]);
    assert!(is_sent(&state, "r1"));
    assert_eq!(notifier.titles(), ["A"]);
}

#[test]
fn it_gives_up_after_five_attempts_and_marks_the_reminder_as_sent() {
    let (state, clock) = test_state();
    let (notifier, sink) = (FakeNotifier::failing(100), FakeSink::default());
    add_task(&state, "t1", "A");
    add_reminder(&state, "r1", "t1", "2026-03-10T10:00:00Z");
    let mut engine = Engine::default();

    let mut last = TickReport::default();
    for _ in 0..MAX_ATTEMPTS {
        last = engine.tick(&state, &notifier, &sink).expect("tick");
        clock.advance(Duration::seconds(120));
    }

    assert_eq!(last.given_up, ["r1"]);
    assert!(is_sent(&state, "r1"));
    assert!(notifier.titles().is_empty());
    assert_eq!(
        engine.tick(&state, &notifier, &sink).expect("tick"),
        TickReport::default()
    );
}

#[test]
fn backoff_follows_the_specification() {
    let waits: Vec<i64> = (1..=4).map(backoff_seconds).collect();
    assert_eq!(waits, [30, 60, 120, 120]);
}

#[test]
fn reminders_missed_for_less_than_24_hours_fire_on_the_first_tick() {
    let (state, clock) = test_state();
    let (notifier, sink) = (FakeNotifier::default(), FakeSink::default());
    add_task(&state, "t1", "Perdido");
    add_reminder(&state, "r1", "t1", "2026-03-10T12:00:00Z");

    clock.advance(Duration::hours(20));
    let report = Engine::default()
        .tick(&state, &notifier, &sink)
        .expect("tick");

    assert_eq!(report.fired, ["r1"]);
    assert!(report.expired.is_empty());
}

#[test]
fn reminders_missed_for_more_than_24_hours_are_expired_without_notifying() {
    let (state, clock) = test_state();
    let (notifier, sink) = (FakeNotifier::default(), FakeSink::default());
    add_task(&state, "t1", "Antiguo");
    add_reminder(&state, "r1", "t1", "2026-03-10T10:30:00Z");

    clock.advance(Duration::hours(24) + Duration::minutes(31));
    let report = Engine::default()
        .tick(&state, &notifier, &sink)
        .expect("tick");

    assert_eq!(report.expired, ["r1"]);
    assert!(report.fired.is_empty());
    assert!(notifier.titles().is_empty() && sink.0.lock().expect("lock").is_empty());
    assert!(is_sent(&state, "r1"));
}

#[test]
fn exactly_24_hours_overdue_still_fires() {
    let (state, clock) = test_state();
    let (notifier, sink) = (FakeNotifier::default(), FakeSink::default());
    add_task(&state, "t1", "Justo");
    add_reminder(&state, "r1", "t1", "2026-03-10T10:00:00Z");

    clock.advance(Duration::hours(24));
    let report = Engine::default()
        .tick(&state, &notifier, &sink)
        .expect("tick");
    assert_eq!(report.fired, ["r1"]);
}

#[test]
fn completed_and_trashed_tasks_do_not_fire_and_do_not_keep_the_loop_busy() {
    let (state, clock) = test_state();
    let (notifier, sink) = (FakeNotifier::default(), FakeSink::default());
    add_task(&state, "done", "Hecha");
    add_task(&state, "gone", "Borrada");
    add_reminder(&state, "r1", "done", "2026-03-10T10:05:00Z");
    add_reminder(&state, "r2", "gone", "2026-03-10T10:05:00Z");
    let now = state.clock.now_string();
    state
        .db
        .write(|tx| {
            tasks::set_completed(tx, "done", true, &now)?;
            Ok(tasks::soft_delete(tx, "gone", &now)?)
        })
        .expect("close tasks");

    clock.advance(Duration::minutes(10));
    let mut engine = Engine::default();
    assert_eq!(
        engine.tick(&state, &notifier, &sink).expect("tick"),
        TickReport::default()
    );
    assert_eq!(wait_seconds(&engine, &state), 60);
}

#[test]
fn reopening_a_task_makes_its_pending_reminder_fire() {
    let (state, clock) = test_state();
    let (notifier, sink) = (FakeNotifier::default(), FakeSink::default());
    add_task(&state, "t1", "A");
    add_reminder(&state, "r1", "t1", "2026-03-10T10:05:00Z");
    let now = state.clock.now_string();
    state
        .db
        .write(|tx| Ok(tasks::set_completed(tx, "t1", true, &now)?))
        .expect("complete");
    clock.advance(Duration::minutes(10));
    let mut engine = Engine::default();
    assert!(
        engine
            .tick(&state, &notifier, &sink)
            .expect("tick")
            .fired
            .is_empty()
    );

    let later = state.clock.now_string();
    state
        .db
        .write(|tx| Ok(tasks::set_completed(tx, "t1", false, &later)?))
        .expect("reopen");

    assert_eq!(
        engine.tick(&state, &notifier, &sink).expect("tick").fired,
        ["r1"]
    );
}

#[test]
fn the_wait_is_capped_at_sixty_seconds_and_shortened_by_the_next_reminder() {
    let (state, _clock) = test_state();
    let engine = Engine::default();
    assert_eq!(wait_seconds(&engine, &state), 60);

    add_task(&state, "t1", "A");
    add_reminder(&state, "r1", "t1", "2026-03-10T11:00:00Z");
    assert_eq!(wait_seconds(&engine, &state), 60);

    add_reminder(&state, "r1", "t1", "2026-03-10T10:00:20Z");
    assert_eq!(wait_seconds(&engine, &state), 20);
}

#[test]
fn a_new_zone_offset_is_seen_by_recalculation() {
    let (state, clock) = test_state();
    let (notifier, sink) = (FakeNotifier::default(), FakeSink::default());
    add_task(&state, "t1", "A");
    let now = state.clock.now_string();
    let zone = FixedOffset::east_opt(3600).expect("zone");
    state
        .db
        .write(|tx| {
            tx.execute(
                "UPDATE tasks SET due_date = '2026-03-10', due_time = '12:00' WHERE id = 't1'",
                [],
            )?;
            reminders::replace_unsent(
                tx,
                "t1",
                &[NewReminder {
                    id: "r1".into(),
                    notify_at: "2026-03-10T10:45:00Z".into(),
                    offset_minutes: Some(15),
                    repeat: None,
                }],
                &now,
            )?;
            // The user moves the task two hours later: the reminder follows.
            tx.execute("UPDATE tasks SET due_time = '14:00' WHERE id = 't1'", [])?;
            Ok(reminders::recalculate(tx, "t1", &zone)?)
        })
        .expect("recalculate");

    clock.advance(Duration::hours(2));
    assert!(
        Engine::default()
            .tick(&state, &notifier, &sink)
            .expect("tick")
            .fired
            .is_empty()
    );
    clock.advance(Duration::minutes(50));
    assert_eq!(
        Engine::default()
            .tick(&state, &notifier, &sink)
            .expect("tick")
            .fired,
        ["r1"]
    );
}

#[tokio::test]
async fn the_loop_fires_after_a_wake_up_without_waiting_for_the_cap() {
    let (state, clock) = test_state();
    let state = Arc::new(state);
    let notifier = Arc::new(FakeNotifier::default());
    let sink = Arc::new(FakeSink::default());
    add_task(&state, "t1", "Aviso");
    add_reminder(&state, "r1", "t1", "2026-03-10T10:30:00Z");

    let handle = tokio::spawn(run(
        Arc::clone(&state),
        Arc::clone(&notifier) as Arc<dyn Notifier>,
        Arc::clone(&sink) as Arc<dyn FiredSink>,
    ));
    tokio::time::sleep(StdDuration::from_millis(100)).await;
    assert!(notifier.titles().is_empty());

    clock.advance(Duration::minutes(31));
    state.wake.notify_one();
    for _ in 0..100 {
        if !notifier.titles().is_empty() {
            break;
        }
        tokio::time::sleep(StdDuration::from_millis(20)).await;
    }
    handle.abort();

    assert_eq!(notifier.titles(), ["Aviso"]);
}

/// Breaks the first notification with a panic, like a bug in the platform's notifier would.
#[derive(Default)]
struct PanicOnce {
    panicked: std::sync::atomic::AtomicBool,
    inner: FakeNotifier,
}

impl Notifier for PanicOnce {
    fn show(&self, notification: &Notification) -> Result<(), AppError> {
        if !self
            .panicked
            .swap(true, std::sync::atomic::Ordering::SeqCst)
        {
            panic!("notifier bug");
        }
        self.inner.show(notification)
    }
}

/// D-104: one broken pass must not silence every reminder until the next start. The reminder was
/// rolled back with the pass, so it sounds on the retry (5 s later).
#[tokio::test]
async fn the_loop_goes_on_after_a_pass_that_panicked() {
    let (state, _) = test_state();
    let state = Arc::new(state);
    let notifier = Arc::new(PanicOnce::default());
    add_task(&state, "t1", "Aviso");
    add_reminder(&state, "r1", "t1", "2026-03-10T09:59:00Z");

    let handle = tokio::spawn(run(
        Arc::clone(&state),
        Arc::clone(&notifier) as Arc<dyn Notifier>,
        Arc::new(FakeSink::default()) as Arc<dyn FiredSink>,
    ));
    for _ in 0..200 {
        if !notifier.inner.titles().is_empty() {
            break;
        }
        tokio::time::sleep(StdDuration::from_millis(50)).await;
    }
    assert!(!handle.is_finished(), "the loop stopped");
    handle.abort();
    assert_eq!(notifier.inner.titles(), ["Aviso"]);
}

/// A4-05: closing the app ends the loop on its own instead of waiting out its sleep.
#[tokio::test]
async fn the_loop_ends_when_the_app_begins_to_close() {
    let (state, _) = test_state();
    let state = Arc::new(state);
    let handle = tokio::spawn(run(
        Arc::clone(&state),
        Arc::new(FakeNotifier::default()) as Arc<dyn Notifier>,
        Arc::new(FakeSink::default()) as Arc<dyn FiredSink>,
    ));
    tokio::time::sleep(StdDuration::from_millis(100)).await;
    assert!(!handle.is_finished());

    state.begin_shutdown();
    let ended = tokio::time::timeout(StdDuration::from_secs(5), handle).await;
    assert!(ended.is_ok(), "the loop did not stop");
}

use crate::domain::reminders::{Repeat, RepeatUnit};

fn add_repeating(state: &AppState, id: &str, notify_at: &str, repeat: Repeat) {
    let now = state.clock.now_string();
    state
        .db
        .write(|tx| {
            Ok(reminders::replace_unsent(
                tx,
                "t1",
                &[NewReminder {
                    id: id.into(),
                    notify_at: notify_at.into(),
                    offset_minutes: None,
                    repeat: Some(repeat),
                }],
                &now,
            )?)
        })
        .expect("repeating reminder");
}

/// `(notify_at, is_sent, occurrence)` of every reminder, oldest first.
fn series(state: &AppState) -> Vec<(String, bool, i64)> {
    state
        .db
        .read(|conn| {
            Ok(conn
                .prepare("SELECT notify_at, is_sent, occurrence FROM reminders ORDER BY notify_at")?
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
                .collect::<rusqlite::Result<Vec<_>>>()?)
        })
        .expect("series")
}

fn hourly(count: Option<u32>) -> Repeat {
    Repeat {
        every: 1,
        unit: RepeatUnit::Hour,
        count,
        until: None,
        occurrence: 1,
    }
}

#[test]
fn a_repeating_reminder_leaves_its_sounding_as_history_and_schedules_the_next() {
    let (state, clock) = test_state();
    add_task(&state, "t1", "Beber agua");
    add_repeating(&state, "r1", "2026-03-10T10:30:00Z", hourly(None));
    let notifier = FakeNotifier::default();
    let sink = FakeSink::default();
    let mut engine = Engine::default();
    clock.advance(Duration::minutes(30));

    let report = engine.tick(&state, &notifier, &sink).expect("tick");

    assert_eq!(report.fired, ["r1"]);
    assert_eq!(
        series(&state),
        [
            ("2026-03-10T10:30:00Z".to_string(), true, 1),
            ("2026-03-10T11:30:00Z".to_string(), false, 2),
        ]
    );
    clock.advance(Duration::hours(1));
    engine.tick(&state, &notifier, &sink).expect("tick");
    assert_eq!(notifier.titles().len(), 2);
    assert_eq!(series(&state).len(), 3);
}

#[test]
fn a_series_with_a_count_stops_after_its_last_sounding() {
    let (state, clock) = test_state();
    add_task(&state, "t1", "Dos veces");
    add_repeating(&state, "r1", "2026-03-10T10:30:00Z", hourly(Some(2)));
    let notifier = FakeNotifier::default();
    let sink = FakeSink::default();
    let mut engine = Engine::default();

    clock.advance(Duration::minutes(30));
    engine.tick(&state, &notifier, &sink).expect("first");
    clock.advance(Duration::hours(1));
    engine.tick(&state, &notifier, &sink).expect("second");
    clock.advance(Duration::hours(5));
    engine.tick(&state, &notifier, &sink).expect("nothing left");

    assert_eq!(notifier.titles().len(), 2);
    assert_eq!(
        series(&state),
        [
            ("2026-03-10T10:30:00Z".to_string(), true, 1),
            ("2026-03-10T11:30:00Z".to_string(), true, 2),
        ]
    );
}

#[test]
fn a_failed_notification_does_not_advance_the_series() {
    let (state, clock) = test_state();
    add_task(&state, "t1", "Beber agua");
    add_repeating(&state, "r1", "2026-03-10T10:30:00Z", hourly(None));
    let notifier = FakeNotifier::failing(1);
    let mut engine = Engine::default();
    clock.advance(Duration::minutes(30));

    engine
        .tick(&state, &notifier, &FakeSink::default())
        .expect("tick");

    assert_eq!(
        series(&state).len(),
        1,
        "the rollback undid the next sounding too"
    );
    assert!(!is_sent(&state, "r1"));
}

#[test]
fn an_expired_sounding_is_skipped_and_the_series_goes_on_in_the_future() {
    let (state, clock) = test_state();
    add_task(&state, "t1", "Beber agua");
    add_repeating(&state, "r1", "2026-03-10T10:30:00Z", hourly(None));
    let mut engine = Engine::default();
    clock.advance(Duration::days(3));

    let report = engine
        .tick(&state, &FakeNotifier::default(), &FakeSink::default())
        .expect("tick");

    assert_eq!(report.expired, ["r1"]);
    let all = series(&state);
    assert_eq!(all.len(), 2);
    assert!(all[1].0.as_str() > "2026-03-13T10:00:00Z");
    assert!(!all[1].1);
}

#[test]
fn an_event_warns_once_and_a_series_schedules_the_next_occurrence() {
    use crate::services::events::{self, EventInput};

    let (state, clock) = test_state();
    let (notifier, sink) = (FakeNotifier::default(), FakeSink::default());
    let event = events::create(
        &state,
        EventInput {
            title: Some("Seminario".into()),
            start_date: "2026-03-20".into(),
            start_time: Some("12:00".into()),
            rrule: Some("FREQ=WEEKLY;INTERVAL=1".into()),
            reminder_offsets: Some(vec![0]),
            ..EventInput::default()
        },
    )
    .expect("event");
    let waiting = |state: &AppState| -> Vec<String> {
        state
            .db
            .read(|conn| {
                Ok(conn
                    .prepare(
                        "SELECT notify_at FROM event_reminders WHERE is_sent = 0 ORDER BY notify_at",
                    )?
                    .query_map([], |r| r.get(0))?
                    .collect::<rusqlite::Result<_>>()?)
            })
            .expect("rows")
    };
    let first = waiting(&state);
    assert_eq!(first.len(), 1);
    let mut engine = Engine::default();

    // Nothing sounds before its time.
    assert!(
        engine
            .tick(&state, &notifier, &sink)
            .expect("tick")
            .fired
            .is_empty()
    );

    clock.set(dates::parse_instant(&first[0]).expect("instant"));
    let report = engine.tick(&state, &notifier, &sink).expect("tick");
    assert_eq!(report.fired.len(), 1);
    assert_eq!(notifier.titles(), ["Seminario"]);
    assert_eq!(
        sink.0.lock().expect("lock")[0].event_id.as_deref(),
        Some(event.id.as_str())
    );

    let next = waiting(&state);
    assert_eq!(next.len(), 1, "the series keeps one warning waiting");
    let gap = dates::parse_instant(&next[0]).expect("next")
        - dates::parse_instant(&first[0]).expect("first");
    assert!(
        gap >= Duration::days(6) && gap <= Duration::days(8),
        "next occurrence is a week later, got {gap}"
    );
    assert!(
        engine
            .tick(&state, &notifier, &sink)
            .expect("tick")
            .fired
            .is_empty()
    );
}
