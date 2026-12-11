<script lang="ts">
  import { tr } from "../../lib/i18n.svelte";
  import { flip } from "svelte/animate";
  import { fade, fly } from "svelte/transition";
  import Plus from "@lucide/svelte/icons/plus";
  import X from "@lucide/svelte/icons/x";
  import Check from "@lucide/svelte/icons/check";
  import Play from "@lucide/svelte/icons/play";
  import Pause from "@lucide/svelte/icons/pause";
  import RotateCcw from "@lucide/svelte/icons/rotate-ccw";
  import Droplet from "@lucide/svelte/icons/droplet";
  import ListChecks from "@lucide/svelte/icons/list-checks";
  import Bell from "@lucide/svelte/icons/bell";
  import { mmss, todayKey, whenLabel } from "../../lib/format";
  import { parseReminder } from "../../lib/remind";
  import { store, saveTodos, addTodo, addWater, pomoToggle, pomoReset } from "../state.svelte";

  let draft = $state("");

  const left = $derived(store.todos.filter((t) => !t.done).length);
  const doneCount = $derived(store.todos.length - left);
  const sorted = $derived([...store.todos].sort((a, b) => Number(a.done) - Number(b.done)));

  // Selagi mengetik, tunjukkan kapan pengingatnya akan berbunyi.
  const upcoming = $derived(parseReminder(draft));
  function add() {
    if (addTodo(draft)) draft = "";
  }
  function toggle(id: string) {
    store.todos = store.todos.map((t) => (t.id === id ? { ...t, done: !t.done, day: todayKey() } : t));
    saveTodos();
  }
  function remove(id: string) {
    store.todos = store.todos.filter((t) => t.id !== id);
    saveTodos();
  }

  const total = $derived((store.pomo.mode === "focus" ? store.settings.focusMin : store.settings.breakMin) * 60_000);
  const progress = $derived(total > 0 ? 1 - store.pomoLeft / total : 0);
  const R = 40;
  const C = 2 * Math.PI * R;

  const goal = $derived(store.settings.waterGoal);
  const water = $derived(store.water.day === todayKey() ? store.water.count : 0);

  function setWater(n: number) {
    addWater(n - water);
  }
</script>

<div class="today">
  <div class="todo-col">
    <div class="head">
      {#if store.todos.length}<span class="big tnum">{doneCount}<span class="of">/{store.todos.length}</span></span>{/if}
      <span class="count">
        {#if store.todos.length === 0}{tr("Tugas hari ini")}{:else if left === 0}{tr("Semua tugas selesai")}{:else}{tr("tugas selesai hari ini")}{/if}
      </span>
    </div>

    <form
      class="add"
      onsubmit={(e) => {
        e.preventDefault();
        add();
      }}
    >
      <Plus size={15} strokeWidth={2.2} />
      <input bind:value={draft} placeholder={tr("Tugas, atau: jam 3 kirim laporan")} maxlength="200" />
    </form>
    {#if upcoming}
      <div class="preview" in:fade={{ duration: 150 }}>
        <Bell size={11} strokeWidth={2.4} />{tr("Diingatkan {when}", { when: whenLabel(upcoming.at) })}
      </div>
    {/if}

    {#if store.todos.length === 0}
      <div class="empty" in:fade={{ duration: 200 }}>
        <span class="eico"><ListChecks size={16} strokeWidth={2} /></span>
        <span>{tr("Belum ada tugas. Tulis satu di atas, lalu tekan Enter.")}</span>
      </div>
    {/if}
    <ul class="list scroll">
      {#each sorted as t (t.id)}
        <li class:done={t.done} animate:flip={{ duration: 300 }} in:fly={{ y: -6, duration: 200 }} out:fade={{ duration: 120 }}>
          <button class="check" role="checkbox" aria-checked={t.done} aria-label={tr("Tandai selesai")} onclick={() => toggle(t.id)}>
            {#if t.done}<Check size={11} strokeWidth={3} />{/if}
          </button>
          <span class="text" title={t.text}>{t.text}</span>
          {#if t.at && !t.done}
            <span class="when tnum" class:late={t.rang}><Bell size={10} strokeWidth={2.6} />{whenLabel(t.at, new Date(store.now))}</span>
          {/if}
          <button class="del icon-btn" title={tr("Hapus")} onclick={() => remove(t.id)}><X size={13} strokeWidth={2.2} /></button>
        </li>
      {/each}
    </ul>
  </div>

  <div class="side">
    <div class="card pomo">
      <div class="ring" data-mode={store.pomo.mode}>
        <svg width="66" height="66" viewBox="0 0 96 96" aria-hidden="true">
          <circle cx="48" cy="48" r={R} class="track" />
          <circle cx="48" cy="48" r={R} class="prog" stroke-dasharray={C} stroke-dashoffset={C * (1 - progress)} />
        </svg>
        <div class="time tnum">{mmss(store.pomoLeft)}</div>
      </div>
      <div class="pomo-right">
        <div class="pomo-modes">
          <button class:on={store.pomo.mode === "focus"} onclick={() => pomoReset("focus")}>{tr("Fokus")}</button>
          <button class:on={store.pomo.mode === "break"} onclick={() => pomoReset("break")}>{tr("Istirahat")}</button>
        </div>
        <div class="pomo-ctl">
          <button class="round primary" title={store.pomo.running ? tr("Jeda") : "Mulai"} onclick={pomoToggle}>
            {#if store.pomo.running}<Pause size={13} fill="currentColor" strokeWidth={1.5} />{:else}<Play
                size={13}
                fill="currentColor"
                strokeWidth={1.5}
                style="margin-left:1px"
              />{/if}
          </button>
          <button class="round" title={tr("Ulang")} onclick={() => pomoReset()}><RotateCcw size={12} strokeWidth={2.2} /></button>
        </div>
      </div>
    </div>

    <div class="card water">
      <div class="wtop">
        <span>{tr("Air minum")}</span>
        <span class="wcount tnum"><b>{water}</b> / {goal}</span>
      </div>
      <div class="drops">
        {#each Array(goal) as _, i (i)}
          <button
            class="drop"
            class:full={i < water}
            title="{tr("{n} gelas", { n: i + 1 })}"
            onclick={() => setWater(i + 1 === water ? i : i + 1)}
          >
            <Droplet size={15} strokeWidth={2} fill={i < water ? "currentColor" : "none"} />
          </button>
        {/each}
      </div>
    </div>
  </div>
</div>

<style>
  .today {
    display: flex;
    gap: 14px;
    padding: 0 16px;
  }
  .todo-col {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  .head {
    display: flex;
    align-items: baseline;
    gap: 8px;
    padding: 0 4px 8px;
  }
  .big {
    font-size: 26px;
    font-weight: 750;
    letter-spacing: -0.03em;
    line-height: 1;
    background: linear-gradient(135deg, #ffd60a, #ff9f0a);
    -webkit-background-clip: text;
    background-clip: text;
    color: transparent;
  }
  .of {
    font-size: 15px;
    font-weight: 600;
    color: rgb(var(--ink) / 0.4);
  }
  .count {
    font-size: 12px;
    color: rgb(var(--ink) / 0.55);
  }
  .add {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 32px;
    padding: 0 12px;
    border-radius: 16px;
    background: rgb(var(--ink) / 0.08);
    border: 1px solid transparent;
    color: var(--text-3);
    transition:
      border-color 0.15s,
      box-shadow 0.2s;
  }
  .add:focus-within {
    border-color: color-mix(in srgb, var(--accent) 65%, transparent);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 24%, transparent);
    color: var(--accent);
  }
  .add input {
    flex: 1;
    background: none;
    border: none;
    outline: none;
    font-size: 13px;
    color: var(--text);
  }
  .add input::placeholder {
    color: var(--text-3);
  }
  .preview {
    display: flex;
    align-items: center;
    gap: 5px;
    padding: 6px 12px 0;
    font-size: 11.5px;
    font-weight: 600;
    color: var(--orange);
  }
  .when {
    flex: none;
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 2px 7px;
    border-radius: 8px;
    font-size: 10.5px;
    font-weight: 600;
    white-space: nowrap;
    color: var(--orange);
    background: color-mix(in srgb, var(--orange) 15%, transparent);
  }
  .when.late {
    color: var(--red);
    background: color-mix(in srgb, var(--red) 15%, transparent);
  }
  .empty {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 10px;
    margin-top: 10px;
    padding: 12px 14px;
    border-radius: 14px;
    border: 1px dashed rgb(var(--ink) / 0.12);
    font-size: 12px;
    line-height: 1.4;
    color: rgb(var(--ink) / 0.5);
  }
  .eico {
    flex: none;
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    border-radius: 10px;
    color: #ff9f0a;
    background: rgba(255, 159, 10, 0.14);
  }
  .list {
    list-style: none;
    margin-top: 6px;
    max-height: 132px;
  }
  li {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 34px;
    padding: 0 4px 0 6px;
    border-radius: 8px;
    transition: background 0.15s;
  }
  li:hover {
    background: var(--fill-3);
  }
  .check {
    flex: none;
    display: grid;
    place-items: center;
    width: 18px;
    height: 18px;
    border-radius: 50%;
    border: 1.5px solid var(--text-3);
    color: var(--accent-ink);
    transition:
      background 0.2s,
      border-color 0.2s,
      transform 0.3s var(--spring);
  }
  .check:active {
    transform: scale(0.85);
  }
  li.done .check {
    background: var(--accent);
    border-color: var(--accent);
  }
  .text {
    flex: 1;
    min-width: 0;
    font-size: 13px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    transition: color 0.2s;
  }
  li.done .text {
    color: var(--text-3);
    text-decoration: line-through;
    text-decoration-color: var(--text-3);
  }
  .del {
    width: 24px;
    height: 24px;
    opacity: 0;
  }
  li:hover .del {
    opacity: 1;
  }

  .side {
    flex: none;
    width: 214px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .card {
    border-radius: 16px;
    background: rgb(var(--ink) / 0.07);
    padding: 10px 12px;
  }
  .pomo {
    background: linear-gradient(150deg, rgba(255, 159, 10, 0.24), rgba(255, 94, 58, 0.07));
    box-shadow: inset 0 0 0 0.5px rgba(255, 159, 10, 0.3);
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px;
  }
  .pomo-right {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 8px;
  }
  .pomo-modes {
    display: flex;
    padding: 2px;
    border-radius: 8px;
    background: var(--fill-2);
    width: 100%;
  }
  .pomo-modes button {
    flex: 1 1 auto;
    padding: 0 4px;
    white-space: nowrap;
    height: 22px;
    border-radius: 6px;
    font-size: 11px;
    font-weight: 550;
    color: var(--text-2);
    transition: all 0.2s;
  }
  .pomo-modes button.on {
    background: rgb(var(--ink) / 0.13);
    color: var(--text);
    box-shadow: 0 1px 2px rgba(0, 0, 0, 0.25);
  }
  .ring {
    position: relative;
    flex: none;
    --c: #ff9f0a;
  }
  .ring[data-mode="break"] {
    --c: var(--green);
  }
  .ring svg {
    transform: rotate(-90deg);
    display: block;
  }
  .track {
    fill: none;
    stroke: var(--fill);
    stroke-width: 8;
  }
  .prog {
    fill: none;
    stroke: var(--c);
    stroke-width: 8;
    stroke-linecap: round;
    transition: stroke-dashoffset 0.3s linear;
  }
  .time {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    font-size: 14px;
    font-weight: 700;
    letter-spacing: -0.02em;
  }
  .pomo-ctl {
    display: flex;
    gap: 8px;
  }
  .round {
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    border-radius: 50%;
    background: var(--fill);
    color: var(--text);
    transition:
      transform 0.25s var(--spring),
      background 0.15s;
  }
  .round:hover {
    background: rgba(120, 120, 128, 0.36);
  }
  .round:active {
    transform: scale(0.88);
  }
  .round.primary {
    background: var(--accent);
    color: var(--accent-ink);
  }

  .water {
    background: linear-gradient(150deg, rgba(100, 210, 255, 0.2), rgba(10, 132, 255, 0.06));
    box-shadow: inset 0 0 0 0.5px rgba(100, 210, 255, 0.28);
  }
  .wtop {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    font-size: 12px;
    color: var(--text-2);
    margin-bottom: 8px;
  }
  .wcount b {
    color: var(--text);
    font-size: 14px;
  }
  .drops {
    display: flex;
    flex-wrap: wrap;
    gap: 2px;
  }
  .drop {
    display: grid;
    place-items: center;
    width: 19px;
    height: 24px;
    color: var(--text-3);
    transition:
      color 0.2s,
      transform 0.3s var(--spring);
  }
  .drop:hover {
    transform: translateY(-2px);
  }
  .drop.full {
    color: #64d2ff;
  }
</style>
