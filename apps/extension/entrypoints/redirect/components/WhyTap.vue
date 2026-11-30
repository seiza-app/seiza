<script lang="ts" setup>
import type { WhyReason } from '@lock-in/core';

const why = defineModel<WhyReason | undefined>({ required: true });

const reasons: { id: WhyReason; label: string }[] = [
  { id: 'bored', label: 'Bored' },
  { id: 'stuck', label: 'Stuck' },
  { id: 'tired', label: 'Tired' },
  { id: 'curious', label: 'Curious' },
];
</script>

<template>
  <fieldset>
    <legend>What brought you here?</legend>
    <button
      v-for="reason in reasons"
      :key="reason.id"
      type="button"
      class="card chip"
      :aria-pressed="why === reason.id"
      @click="why = why === reason.id ? undefined : reason.id"
    >
      {{ reason.label }}
    </button>
  </fieldset>
</template>

<style scoped>
fieldset {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin: 0;
  padding: 0;
  border: 0;
}

/* The question, in the logbook's italic: something to wonder about, not a form to fill. */
legend {
  margin-bottom: 10px;
  padding: 0;
  color: var(--dim);
  font: italic 400 15px/1.3 var(--serif);
}

/* An answer to tap: small lit corners to aim at. The picked one glows like a star. */
.chip {
  --t: rgb(185 204 255 / 0.4);
  --tl: 5px;
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 6px 12px;
  color: #d3d9ec;
  font-size: 13px;
  transition: transform 300ms var(--spring);
}

.chip::before {
  border-radius: 3px;
  background-color: rgb(8 11 22 / 0.8);
}

.chip:not(:disabled):hover,
.chip:focus-visible {
  --t: var(--tick-bright);
  --tl: 9px;
  color: var(--starlight);
}

.chip[aria-pressed='true'],
.chip[aria-pressed='true']:not(:disabled):hover {
  --t: var(--glow);
  color: var(--starlight);
  transform: scale(1.05);
}

.chip[aria-pressed='true']::before,
.chip[aria-pressed='true']:not(:disabled):hover::before {
  border-color: color-mix(in srgb, var(--glow) 30%, transparent);
  background-color: color-mix(in srgb, var(--glow) 9%, rgb(8 11 22 / 0.8));
}

/* The picked answer's star, ahead of its word. */
.chip[aria-pressed='true']::after {
  content: '';
  order: -1;
  width: 5px;
  height: 5px;
  border-radius: 50%;
  background: var(--glow);
  box-shadow:
    0 0 4px 1px var(--glow),
    0 0 12px 3px color-mix(in srgb, var(--glow) 45%, transparent);
}

@media (prefers-reduced-motion: reduce) {
  .chip {
    transition: none;
  }
}
</style>
