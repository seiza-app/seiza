<script lang="ts" setup>
defineProps<{ label: string; disabled?: boolean }>();
const checked = defineModel<boolean>({ required: true });
</script>

<template>
  <button
    class="toggle"
    type="button"
    role="switch"
    :aria-checked="checked"
    :disabled="disabled"
    @click="checked = !checked"
  >
    <span class="label">{{ label }}</span>
    <span class="track" aria-hidden="true"><span class="thumb" /></span>
  </button>
</template>

<style scoped>
.toggle {
  display: flex;
  align-items: center;
  gap: 10px;
  width: 100%;
  padding: 8px 0;
  background: none;
  font-size: 13px;
  text-align: left;
}

.label {
  flex: 1;
}

.toggle:focus-visible {
  outline-offset: 2px;
}

.toggle:disabled {
  cursor: default;
  opacity: 0.5;
}

/* A small square track in the clickable blue, with a dot that slides across and glows when on. */
.track {
  flex: none;
  position: relative;
  width: 34px;
  height: 18px;
  box-sizing: border-box;
  border: 1px solid var(--act-line);
  border-radius: 3px;
  transition: border-color 400ms;
}

.toggle:not(:disabled):hover .track {
  border-color: rgb(185 204 255 / 0.5);
}

.track::after {
  content: '';
  position: absolute;
  top: 4px;
  left: 4px;
  width: 8px;
  height: 8px;
  border-radius: 50%;
  background: var(--act);
  transition:
    translate 400ms var(--ease),
    background 400ms,
    box-shadow 400ms;
}

[aria-checked='true'] .track,
.toggle[aria-checked='true']:not(:disabled):hover .track {
  border-color: rgb(159 227 201 / 0.4);
}

[aria-checked='true'] .track::after {
  translate: 16px 0;
  background: #9fe3c9;
  box-shadow: 0 0 8px #9fe3c9;
}

@media (prefers-reduced-motion: reduce) {
  .track,
  .track::after {
    transition: none;
  }
}
</style>
