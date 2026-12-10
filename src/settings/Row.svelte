<script lang="ts">
  import type { Snippet } from "svelte";
  let { label, sub, children, stack = false }: { label: string; sub?: string; children?: Snippet; stack?: boolean } = $props();
</script>

<div class="row" class:stack>
  <div class="txt">
    <div class="label">{label}</div>
    {#if sub}<div class="sub">{sub}</div>{/if}
  </div>
  {#if children}<div class="ctl">{@render children()}</div>{/if}
</div>

<style>
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    min-height: 44px;
    padding: 9px 14px;
  }
  .row + :global(.row) {
    border-top: 0.5px solid var(--hair);
  }
  .row.stack {
    flex-direction: column;
    align-items: stretch;
    gap: 8px;
  }
  .txt {
    min-width: 0;
  }
  .label {
    font-size: 13px;
  }
  .sub {
    font-size: 11.5px;
    color: var(--text-2);
    margin-top: 1px;
    /* Alamat file yang panjang dipatahkan, jangan sampai menimpa tombol. */
    overflow-wrap: anywhere;
  }
  .ctl {
    display: flex;
    align-items: center;
    gap: 8px;
    flex: none;
  }
  .row.stack .ctl {
    flex: auto;
  }
</style>
