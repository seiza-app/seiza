<script setup lang="ts">
import { starPalette } from '@lock-in/core';
import { useId } from 'vue';

// The color of a profile's stars in the night sky, on the profile's card: a row of stars, the
// picked one ringed and aglow. The same picker is in the browser extension's settings
// (apps/extension/components/StarColorPicker.vue); this copy is styled for the reticle look.
defineProps<{ color: string; profileName: string }>();
const emit = defineEmits<{ 'update:color': [color: string] }>();
const group = useId();
</script>

<template>
  <div class="colors" role="radiogroup" :aria-label="`Star color for ${profileName}`">
    <label v-for="entry in starPalette" :key="entry.color" class="swatch" :title="entry.name">
      <input
        type="radio"
        :name="group"
        :value="entry.color"
        :checked="entry.color === color"
        :aria-label="entry.name"
        @change="emit('update:color', entry.color)"
      />
      <span class="swatch-dot" :style="{ '--star': entry.color }" aria-hidden="true" />
    </label>
  </div>
</template>

<style scoped>
.colors {
  display: flex;
  flex-wrap: wrap;
  gap: 7px;
}

.swatch {
  position: relative;
  display: grid;
  place-items: center;
  cursor: pointer;
}

input {
  position: absolute;
  opacity: 0;
  pointer-events: none;
}

.swatch-dot {
  width: 18px;
  height: 18px;
  border-radius: 50%;
  background: var(--star);
  box-shadow: 0 0 0 1px rgb(255 255 255 / 0.12);
  transition:
    box-shadow 250ms,
    transform 300ms var(--spring);
}

.swatch:hover .swatch-dot {
  transform: scale(1.12);
}

/* The picked star: ringed in its own color, and glowing. */
input:checked + .swatch-dot {
  box-shadow:
    0 0 0 2px #0b0f1e,
    0 0 0 3px var(--star),
    0 0 14px 3px var(--star);
}

input:focus-visible + .swatch-dot {
  outline: 1px solid var(--starlight);
  outline-offset: 5px;
}

@media (prefers-reduced-motion: reduce) {
  .swatch-dot {
    transition: none;
  }
}
</style>
