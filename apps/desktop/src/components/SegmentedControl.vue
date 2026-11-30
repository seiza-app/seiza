<script setup lang="ts" generic="T extends string">
// A segmented switch, like an instrument's: one of a few options, the picked one lit, each with
// an optional second line saying what it does. One that doesn't apply can be turned off.
defineProps<{
  options: { id: T; label: string; detail?: string; title?: string; disabled?: boolean }[];
  label: string;
}>();
const value = defineModel<T>({ required: true });
</script>

<template>
  <span class="card segments" role="group" :aria-label="label">
    <button
      v-for="option in options"
      :key="option.id"
      type="button"
      :title="option.title"
      :aria-pressed="value === option.id"
      :disabled="option.disabled"
      @click="value = option.id"
    >
      {{ option.label }}
      <span v-if="option.detail" class="detail">{{ option.detail }}</span>
    </button>
  </span>
</template>

<style scoped>
.segments {
  display: grid;
  grid-auto-flow: column;
  grid-auto-columns: 1fr;
  gap: 2px;
  padding: 2px;
}

.segments {
  border-radius: 4px;
}

button {
  padding: 6px 4px;
  border-radius: 2px;
  background: none;
  color: var(--act);
  font-size: 12.5px;
  line-height: 1.3;
  transition:
    color 300ms,
    background 300ms;
}

button:not(:disabled):hover {
  background: var(--act-fill);
}

button:disabled {
  cursor: default;
  opacity: 0.35;
}

.detail {
  display: block;
  margin-top: 1px;
  color: var(--faint);
  font-size: 11px;
}

/* The picked one: starlight, with a star beside it in its color (the glow, or the profile's). */
button[aria-pressed='true'] {
  background: rgb(245 200 107 / 0.06);
  color: var(--starlight);
}

button[aria-pressed='true']::before {
  content: '';
  display: inline-block;
  width: 4px;
  height: 4px;
  margin: 0 7px 2px 0;
  border-radius: 50%;
  background: var(--c, #ffe6ad);
  box-shadow: 0 0 5px 1px var(--c, var(--glow));
  vertical-align: middle;
}

button[aria-pressed='true'] .detail {
  color: var(--dim);
}
</style>
