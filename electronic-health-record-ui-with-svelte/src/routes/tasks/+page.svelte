<script lang="ts">
  import { untrack } from "svelte";
  import { Busy } from "#lib/busy.svelte.js";
  import { noAnswer } from "#lib/data-age.js";
  import { call, commonProblem, type ApiResult } from "#lib/api.js";
  import { handle } from "#lib/answers.js";
  import {
    overdue,
    reasonProblem,
    siteToday,
    sourceAnchor,
    TEAMS,
    loadTasks,
    withMore,
    type TaskItem,
  } from "#lib/tasks.js";
  import DataAge from "#lib/DataAge.svelte";
  import DrillMark from "#lib/DrillMark.svelte";
  import RuleSource from "#lib/RuleSource.svelte";
  import { ListRead } from "#lib/list-read.svelte.js";
  import { page } from "$app/state";
  import { DEFAULT_LOCALE, localizePath } from "#lib/locales.js";
  import { ltr, TEXT } from "#lib/i18n.js";
  import Said from "#lib/Said.svelte";

  const locale = $derived(page.data.locale ?? DEFAULT_LOCALE);
  const busy = new Busy();
  let team = $state<string>("clinician");
  let read = $state(new ListRead());
  let items = $state<TaskItem[] | null>(null);
  let more = $state(false);
  // Where the next page starts, how many pages the reader has asked for, and why the last of them did not come.
  let next = $state<string | null>(null);
  let pages = 1;
  let moreFailed = $state<string | null>(null);
  // Open tasks the service leaves off for legal reasons. An empty list with some hidden is not "no tasks".
  let hidden = $state(0);
  let zone = $state("UTC");
  let message = $state<string | null>(null);
  // The task whose close form is open, and what is in it.
  let closing = $state<string | null>(null);
  let outcome = $state<"done" | "cancelled">("done");
  let reason = $state("");
  let reasonError = $state<string | null>(null);
  const today = $derived(siteToday(new Date(), zone));
  let ticket = 0;

  function clearList() {
    items = null;
    read = new ListRead();
    pages = 1;
    next = null;
    moreFailed = null;
    closing = null;
    reason = "";
    reasonError = null;
  }

  function failed(res: ApiResult, appending = false) {
    const problem = commonProblem(res.status, res.body) ?? "error";
    if (appending && noAnswer(res.status)) {
      moreFailed = TEXT[problem];
      return;
    }
    if (read.keeps(res.status, items !== null)) return;
    // A refusal on any page applies to the whole team's list.
    clearList();
    message =
      problem === "forbidden"
        ? TEXT.tkNotYours.replace(
            "{team}",
            TEXT.roleNames[team as keyof typeof TEXT.roleNames] ?? team,
          )
        : TEXT[problem];
  }

  async function load(keepMessage = false) {
    const forTeam = team;
    const mine = ++ticket;
    if (!keepMessage) message = null;
    moreFailed = null;
    const res = await loadTasks(forTeam);
    if (forTeam !== team || mine !== ticket) return;
    if (res.status !== 200) return failed(res);

    // Publish the pages together, dated from the first one. A failed refresh keeps the old list's age.
    const refreshed = new ListRead();
    refreshed.keeps(res.status, false);
    let list = res.body.items;
    let last = res.body;
    let loaded = 1;
    while (loaded < pages && last.next) {
      const further = await loadTasks(forTeam, last.next);
      if (forTeam !== team || mine !== ticket) return;
      if (further.status !== 200) return failed(further);
      last = further.body;
      list = withMore(list, last.items);
      loaded += 1;
    }
    read = refreshed;
    pages = loaded;
    items = list;
    more = last.more;
    next = last.next ?? null;
    hidden = last.hidden_by_consent ?? 0;
    zone = last.site_time_zone;
  }

  async function showMore() {
    const after = next;
    if (!after) return;
    await busy.run(async () => {
      const forTeam = team;
      const mine = ++ticket;
      moreFailed = null;
      const res = await loadTasks(forTeam, after);
      if (forTeam !== team || mine !== ticket || items === null) return;
      if (res.status !== 200) return failed(res, true);
      pages += 1;
      items = withMore(items, res.body.items);
      more = res.body.more;
      next = res.body.next ?? null;
      hidden = res.body.hidden_by_consent ?? 0;
    });
  }

  $effect(() => {
    void team;
    untrack(() => {
      // Another team's tasks are never shown, or kept, under this one's name.
      clearList();
      void load();
    });
  });

  function open(t: TaskItem) {
    closing = closing === t.id ? null : t.id;
    outcome = "done";
    reason = "";
    reasonError = null;
  }

  async function close(e: SubmitEvent, t: TaskItem) {
    e.preventDefault();
    const why = reasonProblem(reason);
    if (why) {
      reasonError =
        why === "required" ? TEXT.tkReasonRequired : TEXT.tkReasonTooLong;
      return;
    }
    reasonError = null;
    await busy.run(async () => {
      const res = await call("POST", `/api/tasks/${t.id}/close`, {
        expected_version: t.version,
        status: outcome,
        reason: reason.trim(),
      });
      const again = async () => {
        closing = null;
        await load(true);
      };
      // 409, or 422 for one closed meanwhile: someone else changed it. Read the list again to show what is true now.
      const changed = { say: TEXT.tkChanged, then: again };
      await handle(res, (m) => (message = m), {
        ok: { say: TEXT.tkClosed, then: again },
        conflict: changed,
        invalid: changed,
      });
    });
  }
</script>

<svelte:head><title>{TEXT.tkTitle}</title></svelte:head>
<h1>{TEXT.tkTitle}</h1>
<p>{TEXT.tkIntro}</p>
<form
  onsubmit={(e) => {
    e.preventDefault();
    void busy.run(() => load());
  }}
>
  <label for="t-team">{TEXT.tkTeam}</label>
  <select id="t-team" bind:value={team}>
    {#each TEAMS as t (t)}
      <option value={t}>{TEXT.roleNames[t]}</option>
    {/each}
  </select>
  <button type="submit" disabled={busy.on}>{TEXT.tkShow}</button>
</form>
<Said bind:message />
{#if read.at}
  <DataAge
    list
    lastRead={read.at}
    failed={read.failed}
    {zone}
    busy={busy.on}
    onagain={() => void busy.run(() => load())}
  />
{/if}
{#if items !== null}
  {#if hidden > 0}
    <p>{TEXT.tkHidden.replace("{n}", String(hidden))}</p>
  {/if}
  {#if items.length === 0}
    {#if hidden === 0}
      <p>{TEXT.tkNone}</p>
    {/if}
  {:else}
    <p>{TEXT.tkCount.replace("{n}", String(items.length))}</p>
    {#if more}
      <p>{TEXT.tkMore.replace("{n}", String(items.length))}</p>
    {/if}
    <ul>
      {#each items as t (t.id)}
        <li>
          <DrillMark drill={t.drill} />
          <strong>{t.title}</strong>
          <p>
            {overdue(t.due_on, today)
              ? TEXT.tkOverdue.replace("{day}", ltr(t.due_on))
              : TEXT.tkDue.replace("{day}", ltr(t.due_on))}
            · {TEXT.tkFrom[t.source.kind]}
            {#if t.reminded_on}
              · {TEXT.tkReminded.replace("{day}", ltr(t.reminded_on))}{/if}
          </p>
          <RuleSource
            rule={t.rule}
            version={t.rule_version}
            source={t.rule_source}
          />
          <a
            href={localizePath(
              `/patients/${t.patient_id}${sourceAnchor(t.source.kind)}`,
              locale,
            )}
          >
            {TEXT.tkOpen}
          </a>
          <button
            type="button"
            disabled={busy.on}
            aria-expanded={closing === t.id}
            onclick={() => open(t)}
          >
            {TEXT.tkCloseLegend}
          </button>
          {#if closing === t.id}
            <form onsubmit={(e) => void close(e, t)}>
              <fieldset>
                <legend>{TEXT.tkCloseLegend}</legend>
                <label>
                  <input
                    type="radio"
                    name="t-outcome-{t.id}"
                    value="done"
                    bind:group={outcome}
                  />
                  {TEXT.tkDone}
                </label>
                <label>
                  <input
                    type="radio"
                    name="t-outcome-{t.id}"
                    value="cancelled"
                    bind:group={outcome}
                  />
                  {TEXT.tkCancel}
                </label>
              </fieldset>
              <label for="t-reason-{t.id}">{TEXT.tkReason}</label>
              <textarea
                id="t-reason-{t.id}"
                rows="2"
                bind:value={reason}
                aria-invalid={reasonError !== null}
                aria-describedby={reasonError
                  ? `t-reason-error-${t.id}`
                  : undefined}></textarea>
              {#if reasonError}<p id="t-reason-error-{t.id}">
                  {reasonError}
                </p>{/if}
              <button type="submit" disabled={busy.on}>{TEXT.tkSave}</button>
            </form>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
  {#if more && next}
    <button type="button" disabled={busy.on} onclick={() => void showMore()}>
      {TEXT.searchMore}
    </button>
  {/if}
  {#if moreFailed}<p role="alert">{moreFailed}</p>{/if}
{/if}
