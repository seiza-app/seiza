<script lang="ts" setup>
const props = defineProps<{ label: string; min: number; max: number; unit: string }>();
const value = defineModel<number>({ required: true });

// Commits on change rather than every keystroke, and snaps the field back into range.
function commit(event: Event) {
  const input = event.target as HTMLInputElement;
  const parsed = Math.round(Number(input.value));
  const next = Number.isFinite(parsed) ? Math.min(props.max, Math.max(props.min, parsed)) : value.value;
  input.value = String(next);
  value.value = next;
}
</script>

<template>
  <!-- The label frames the field and its unit, with corners that light up while it's typed in. -->
  <label class="card number">
    <input type="number" :aria-label="label" :min="min" :max="max" :value="value" @change="commit" />
    <span class="unit mono">{{ unit }}</span>
  </label>
</template>

<style scoped>
.number {
  display: inline-flex;
  flex: none;
  align-items: center;
  gap: 2px;
  padding-right: 8px;
}

input {
  width: 4.5em;
  padding: 6px 4px 6px 8px;
  border: 0;
  outline: 0;
  background: none;
  color: var(--starlight);
  font: 500 13px var(--mono);
  text-align: right;
}
</style>
