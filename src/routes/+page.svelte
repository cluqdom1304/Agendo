<script lang="ts">
  import { onMount, tick } from "svelte";

  import { showDailyNote, showNote } from "$lib/features/notes/navigation";
  import TagDragGhost from "$lib/features/tags/TagDragGhost.svelte";
  import TodoView from "$lib/features/todo/TodoView.svelte";
  import { t } from "$lib/i18n";
  import { ROW_ATTRIBUTE } from "$lib/keymap";
  import AppSidebar from "$lib/shell/AppSidebar.svelte";
  import { listenBackendEvents } from "$lib/shell/backendEvents";
  import DialogHost from "$lib/shell/DialogHost.svelte";
  import { DialogState } from "$lib/shell/dialogs.svelte";
  import EmptyState from "$lib/shell/EmptyState.svelte";
  import { InboxState } from "$lib/shell/inbox.svelte";
  import { dispatchShortcut } from "$lib/shell/shortcuts";
  import { SidebarState } from "$lib/shell/sidebar.svelte";
  import Toast from "$lib/shell/Toast.svelte";
  import TopBar from "$lib/shell/TopBar.svelte";
  import ViewPanel from "$lib/shell/ViewPanel.svelte";
  import { eventsStore } from "$lib/stores/events.svelte";
  import { focusStore } from "$lib/stores/focus.svelte";
  import { habitsStore } from "$lib/stores/habits.svelte";
  import { notesStore } from "$lib/stores/notes.svelte";
  import SlotTip from "$lib/features/calendar/SlotTip.svelte";
  import { folderDrag, slotDrag, tagDrag } from "$lib/stores/tagDrag.svelte";
  import { tagsStore } from "$lib/stores/tags.svelte";
  import { tasksStore } from "$lib/stores/tasks.svelte";
  import { viewStore } from "$lib/stores/view.svelte";
  import type { Task } from "$lib/types";

  const dialogs = new DialogState();

  // Narrow windows fold the sidebar so the panel keeps its room (F19-05).
  const sidebar = new SidebarState(
    typeof window === "undefined" ? Infinity : window.innerWidth,
  );
  // The inbox sits beside Hoy and the calendar, where undated tasks wait to be planned (F20-04).
  const inbox = new InboxState(
    typeof window === "undefined" ? Infinity : window.innerWidth,
  );
  const inboxSection = $derived(
    viewStore.section === "today" ||
      viewStore.section === "upcoming" ||
      viewStore.section === "calendar",
  );
  const inboxShown = $derived(
    inboxSection &&
      (viewStore.section === "calendar" ? inbox.openInCalendar : inbox.open),
  );

  // The tag filter only hides tasks: in the notes there is nothing to warn about.
  const filterShown = $derived(tagsStore.filtered && viewStore.inAgenda);

  // The list shows its own deletion notices; elsewhere they are shown here.
  const lastDeletion = $derived(tasksStore.undoStack.at(-1));

  // The calendar is a separate chunk: it is only requested when a calendar view is shown, so
  // it does not weigh on startup (N-01).
  const loadCalendar = () =>
    import("$lib/features/calendar/CalendarView.svelte");

  // Dialogs and the palette load from `DialogHost`; views are only requested once shown.
  // They are fetched once the shell is idle and then rendered synchronously: awaiting a promise
  // inside the template leaves a frame without sidebar, which made the toolbar jump when
  // switching section.
  let NotesView = $state<
    typeof import("$lib/features/notes/NotesView.svelte").default | null
  >(null);
  let TodayView = $state<
    typeof import("$lib/features/today/TodayView.svelte").default | null
  >(null);
  let UpcomingView = $state<
    typeof import("$lib/features/upcoming/UpcomingView.svelte").default | null
  >(null);
  let HabitsView = $state<
    typeof import("$lib/features/habits/HabitsView.svelte").default | null
  >(null);
  let SummaryView = $state<
    typeof import("$lib/features/summary/SummaryView.svelte").default | null
  >(null);
  let EventsView = $state<
    typeof import("$lib/features/events/EventsView.svelte").default | null
  >(null);

  /** Each view on its own: one that fails to load must not leave the others blank. */
  async function preloadViews() {
    await Promise.allSettled([
      import("$lib/features/notes/NotesView.svelte").then((module) => {
        NotesView = module.default;
      }),
      import("$lib/features/today/TodayView.svelte").then((module) => {
        TodayView = module.default;
      }),
      import("$lib/features/upcoming/UpcomingView.svelte").then((module) => {
        UpcomingView = module.default;
      }),
      import("$lib/features/events/EventsView.svelte").then((module) => {
        EventsView = module.default;
      }),
      import("$lib/features/habits/HabitsView.svelte").then((module) => {
        HabitsView = module.default;
      }),
      import("$lib/features/summary/SummaryView.svelte").then((module) => {
        SummaryView = module.default;
      }),
    ]);
  }
  $effect(() => {
    const timer = setTimeout(() => void preloadViews(), 400);
    return () => clearTimeout(timer);
  });
  $effect(() => {
    if (!viewStore.inAgenda) void preloadViews();
  });

  // The panel is its own chunk (D-98), fetched the first time it has to show.
  let InboxPanel = $state<
    typeof import("$lib/features/inbox/InboxPanel.svelte").default | null
  >(null);
  $effect(() => {
    if (inboxShown && !InboxPanel) {
      void import("$lib/features/inbox/InboxPanel.svelte").then((module) => {
        InboxPanel = module.default;
      });
    }
  });

  function onResize() {
    sidebar.setWidth(window.innerWidth);
    inbox.setWidth(window.innerWidth);
  }

  // Tasks made from a note name it (F10-05): look the titles up as tasks come and go.
  // The key is a string so the effect only reruns when the set of origin notes changes, not on
  // every task edit.
  const sourceNoteKey = $derived(
    [
      ...new Set(
        tasksStore.tasks.flatMap((task) =>
          task.sourceNoteId ? [task.sourceNoteId] : [],
        ),
      ),
    ].join(","),
  );
  $effect(() => {
    if (sourceNoteKey) void notesStore.ensureTitles(sourceNoteKey.split(","));
  });

  // The notes load the first time their section is shown, not at startup (N-01).
  $effect(() => {
    if (viewStore.section === "notes" && notesStore.status === "idle") {
      void notesStore.load();
    }
  });

  // The sidebar is the drop target, so it opens as soon as a drag starts.
  $effect(() => {
    if (tagDrag.active || folderDrag.active) sidebar.reveal();
  });

  onMount(() => {
    tasksStore.filter = (task) => tagsStore.isVisible(task);
    eventsStore.filter = (occurrence) => tagsStore.isVisible(occurrence);
    habitsStore.filter = (habit) =>
      tagsStore.isVisible({ tagIds: habit.tagId ? [habit.tagId] : [] });
    void tagsStore.load();
    void tasksStore.load();
    void viewStore.load();
    void focusStore.load();
    const stop = listenBackendEvents({
      taskReminderFired: (taskId) => tasksStore.onReminderFired(taskId),
      noteReminderFired: (noteId) => notesStore.onReminderFired(noteId),
      tasksChanged: () => void tasksStore.refresh(),
      openTask: (taskId) => void showTask(taskId),
      openNote: (noteId) => void showNote(noteId),
      openEvent: (eventId) => dialogs.openEvent(eventId),
    });
    return () => {
      stop();
      tasksStore.dispose();
    };
  });

  async function openInList(task: Task) {
    dialogs.detailId = null;
    if (!tagsStore.isVisible(task)) tagsStore.showAll();
    viewStore.setMode("list");
    if (!tasksStore.reveal(task.id)) return;
    await tick();
    const row = document.querySelector<HTMLElement>(
      `[${ROW_ATTRIBUTE}][data-task-id="${task.id}"]`,
    );
    row?.focus();
    row?.scrollIntoView?.({ block: "center" });
  }

  /** Shows a task found by the palette in the agenda's list. */
  async function showTask(taskId: string) {
    viewStore.showAgenda();
    await tick();
    const task = tasksStore.find(taskId);
    if (task) await openInList(task);
    else dialogs.detailId = taskId;
  }

  /** The «new» button of the top bar: a note in the notes, a task everywhere else. */
  function createNew() {
    if (viewStore.section === "notes") {
      void notesStore.ensureLoaded().then(() => notesStore.createNote());
    } else if (viewStore.section === "events") {
      dialogs.openNewEvent();
    } else if (viewStore.section === "habits") {
      dialogs.openNewHabit();
    } else {
      dialogs.openNewTask();
    }
  }

  function onKeydown(event: KeyboardEvent) {
    dispatchShortcut(event, {
      section: () => viewStore.section,
      mode: () => viewStore.mode,
      setSection: (section) => viewStore.setSection(section),
      setMode: (mode) => viewStore.setMode(mode),
      openPalette: (mode) => (dialogs.palette = mode),
      newTaskDate: () => {
        const target = tasksStore.defaultTarget();
        return target.section === "agenda" ? target.date : null;
      },
      openNewTask: (date) => dialogs.openNewTask(date),
      createNew,
      modalOpen: () => document.querySelector('[aria-modal="true"]') !== null,
    });
  }
</script>

<svelte:window
  onkeydown={onKeydown}
  onresize={onResize}
  onfocus={() => tasksStore.syncDay()}
/>

<div class="shell">
  <TopBar
    sidebarOpen={sidebar.open}
    filtered={filterShown}
    canGoBack={viewStore.canGoBack}
    canGoForward={viewStore.canGoForward}
    newLabel={viewStore.section === "notes"
      ? t.topBar.newNote
      : viewStore.section === "events"
        ? t.events.newEvent
        : viewStore.section === "habits"
          ? t.habits.newHabit
          : t.newTask.button}
    inboxAvailable={inbox.available && inboxSection}
    inboxOpen={inboxShown}
    onToggleInbox={() => inbox.toggle(viewStore.section === "calendar")}
    focusLabel={focusStore.current ? focusStore.label : null}
    focusTitle={focusStore.current
      ? (tasksStore.find(focusStore.current.taskId)?.title ?? "")
      : ""}
    focusPaused={focusStore.paused}
    onFocusPause={() => void focusStore.pause()}
    onFocusResume={() => void focusStore.resume()}
    onFocusSwitch={() => (dialogs.focusSwitchOpen = true)}
    onFocusFinish={() => void focusStore.stop()}
    onFocusDiscard={() => void focusStore.discard()}
    onToggleSidebar={() => sidebar.toggle()}
    onNew={createNew}
    onBack={() => viewStore.goBack()}
    onForward={() => viewStore.goForward()}
    onSearch={() => (dialogs.palette = "all")}
    onSettings={() => (dialogs.settingsOpen = true)}
  />
  <div class="body">
    <AppSidebar
      open={sidebar.open}
      section={viewStore.section}
      notes={notesStore}
      tags={tagsStore}
      tasks={tasksStore}
      onSection={(section) => viewStore.setSection(section)}
      onOpenNote={(id) => void showNote(id)}
    />
    <div class="page">
      {#if viewStore.ready}
        {#if viewStore.section === "notes"}
          <ViewPanel name="notes" area="notes" layout="flush">
            {#if NotesView}
              <NotesView
                notes={notesStore}
                tags={tagsStore}
                tasks={tasksStore}
                onPreviewTask={(taskId) => (dialogs.detailId = taskId)}
                onOpenTask={(task) => {
                  void openInList(task);
                }}
              />
            {/if}
          </ViewPanel>
        {:else if viewStore.section === "today"}
          <ViewPanel name="today" area="agenda">
            {#if TodayView}
              <TodayView
                store={tasksStore}
                eventStore={eventsStore}
                habitStore={habitsStore}
                notes={notesStore}
                view={viewStore}
                onOpenTask={(taskId) => (dialogs.detailId = taskId)}
                onOpenEvent={(eventId) => dialogs.openEvent(eventId)}
                onOpenNote={(noteId) => void showNote(noteId)}
                onOpenDaily={(date) => void showDailyNote(date)}
                onPlan={() => (dialogs.planOpen = true)}
                onNewTask={(date) => dialogs.openNewTask(date)}
              />
            {/if}
          </ViewPanel>
        {:else if viewStore.section === "upcoming"}
          <ViewPanel name="upcoming" area="agenda">
            {#if UpcomingView}
              <UpcomingView
                store={tasksStore}
                eventStore={eventsStore}
                view={viewStore}
                onOpenTask={(taskId) => (dialogs.detailId = taskId)}
                onOpenEvent={(eventId) => dialogs.openEvent(eventId)}
                onNewTask={() => dialogs.openNewTask()}
              />
            {/if}
          </ViewPanel>
        {:else if viewStore.section === "events"}
          <ViewPanel name="events" area="events">
            {#if EventsView}
              <EventsView
                store={eventsStore}
                view={viewStore}
                onOpenEvent={(eventId) => dialogs.openEvent(eventId)}
                onNewEvent={() => dialogs.openNewEvent()}
                onShowCalendar={() => viewStore.setSection("calendar")}
              />
            {/if}
          </ViewPanel>
        {:else if viewStore.section === "habits"}
          <ViewPanel name="habits" area="habits">
            {#if HabitsView}
              <HabitsView
                store={habitsStore}
                view={viewStore}
                onOpenHabit={(habit) => dialogs.openHabit(habit)}
                onNewHabit={() => dialogs.openNewHabit()}
              />
            {/if}
          </ViewPanel>
        {:else if viewStore.section === "summary"}
          <ViewPanel name="summary" area="summary">
            {#if SummaryView}
              <SummaryView view={viewStore} tags={tagsStore} />
            {/if}
          </ViewPanel>
        {:else if viewStore.mode === "list"}
          <ViewPanel name="tasks" area="agenda">
            <TodoView
              store={tasksStore}
              onNewTask={() => dialogs.openNewTask()}
            />
          </ViewPanel>
        {:else}
          <ViewPanel name="calendar" area="agenda" layout="fixed">
            {#await loadCalendar()}
              <EmptyState variant="loading" title={t.calendar.loading} />
            {:then module}
              <module.default
                store={tasksStore}
                view={viewStore}
                eventStore={eventsStore}
                onOpenTask={(task: Task) => (dialogs.detailId = task.id)}
                onOpenEvent={(eventId: string) => dialogs.openEvent(eventId)}
                onNewEvent={(date: string, time: string | null) =>
                  dialogs.openNewEvent(date, time)}
                onNewTask={(date: string) => dialogs.openNewTask(date)}
                onShowEvents={() => viewStore.setSection("events")}
              />
            {:catch}
              <EmptyState variant="error" title={t.calendar.loadFailed} />
            {/await}
          </ViewPanel>
        {/if}
      {/if}
    </div>
    {#if inboxShown && InboxPanel}
      <InboxPanel
        store={tasksStore}
        onOpenTask={(taskId) => (dialogs.detailId = taskId)}
      />
    {/if}
  </div>
</div>

<TagDragGhost drag={tagDrag} />
<TagDragGhost drag={slotDrag} hint={t.inbox.dragHint} />
<SlotTip drag={slotDrag} />
<TagDragGhost drag={folderDrag} hint={t.notesApp.dragHint} />

{#if viewStore.section !== "tasks"}
  {#if lastDeletion}
    <Toast
      message={t.tasks.deleted}
      actionLabel={t.tasks.undo}
      closeLabel={t.tasks.dismiss}
      onAction={() => void tasksStore.undoDelete()}
      onClose={() => (tasksStore.undoStack = [])}
    />
  {:else if tasksStore.notice}
    <Toast
      kind={tasksStore.notice.kind}
      message={tasksStore.notice.message}
      closeLabel={t.tasks.dismiss}
      onClose={() => tasksStore.dismissNotice()}
    />
  {/if}
{/if}

{#if habitsStore.marked}
  <Toast
    message={t.habits.marked(habitsStore.marked.habit.title)}
    actionLabel={t.habits.undo}
    closeLabel={t.habits.dismiss}
    onAction={() => void habitsStore.undoMark()}
    onClose={() => habitsStore.dismissMarked()}
  />
{:else if habitsStore.deleted}
  <Toast
    message={t.habits.deleted}
    actionLabel={t.habits.undo}
    closeLabel={t.habits.dismiss}
    onAction={() => void habitsStore.undoDelete()}
    onClose={() => habitsStore.dismissDeleted()}
  />
{:else if habitsStore.notice}
  <Toast
    kind={habitsStore.notice.kind}
    message={habitsStore.notice.message}
    closeLabel={t.habits.dismiss}
    onClose={() => habitsStore.dismissNotice()}
  />
{:else if eventsStore.deleted}
  <Toast
    message={t.events.deleted}
    actionLabel={t.events.undo}
    closeLabel={t.events.dismiss}
    onAction={() => void eventsStore.undoDelete()}
    onClose={() => eventsStore.dismissDeleted()}
  />
{:else if eventsStore.notice}
  <Toast
    kind={eventsStore.notice.kind}
    message={eventsStore.notice.message}
    closeLabel={t.events.dismiss}
    onClose={() => eventsStore.dismissNotice()}
  />
{/if}

{#if focusStore.notice}
  <Toast
    kind={focusStore.notice.kind}
    message={focusStore.notice.message}
    closeLabel={t.tasks.dismiss}
    onClose={() => focusStore.dismissNotice()}
  />
{/if}

<DialogHost
  {dialogs}
  onShowTask={(taskId) => void showTask(taskId)}
  onShowInList={(task) => void openInList(task)}
/>

<style>
  .shell {
    display: flex;
    flex-direction: column;
    height: 100%;
    background: var(--sidebar-bg);
  }

  :global(.native-effect) .shell {
    background: var(--sidebar-bg-native);
  }

  .body {
    display: flex;
    flex: 1;
    min-height: 0;
    padding: 0 var(--panel-gap) var(--panel-gap);
  }

  /* The content is a card over the dark window (D-92). Inside it the window surfaces are the
     panel, so sticky headers and fills that used the window colour match the card. */
  .page {
    --bg-window: var(--bg-panel);
    --bg-window-solid: var(--bg-panel);
    --bg-window-native: var(--bg-panel);
    display: flex;
    flex: 1;
    flex-direction: column;
    min-width: 420px;
    min-height: 0;
    overflow: clip;
    border-radius: var(--radius-panel);
    background: var(--bg-panel);
    box-shadow:
      0 0 0 1px var(--panel-border),
      var(--shadow-raised);
  }
</style>
