<script setup lang="ts">
import type { GlowColor } from '@lock-in/core';
import { useId } from 'vue';

// The glow colors unlocked so far, as round swatches in Settings › Sky. The picked one is ringed
// and lit, like a star picked out.
defineProps<{ glows: GlowColor[]; picked: string }>();
const emit = defineEmits<{ pick: [id: string] }>();
const group = useId();
</script>

<template>
  <div class="glows" role="radiogroup" aria-label="Glow color">
    <label v-for="glow in glows" :key="glow.id" class="swatch" :title="glow.name" :style="{ '--glow-c': glow.color }">
      <input
        type="radio"
        :name="group"
        :value="glow.id"
        :checked="glow.id === picked"
        :aria-label="glow.name"
        @change="emit('pick', glow.id)"
      />
      <span class="dot" aria-hidden="true" />
    </label>
  </div>
</template>

<style scoped>
.glows {
  display: flex;
  flex-wrap: wrap;
  gap: 10px;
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

.dot {
  width: 18px;
  height: 18px;
  border-radius: 50%;
  background: var(--glow-c);
  box-shadow: none;
  transition:
    transform 300ms var(--spring),
    box-shadow 400ms;
}

.swatch:hover .dot {
  transform: scale(1.12);
}

/* The picked one: a thin ring in its color, with its glow around it. */
input:checked + .dot {
  box-shadow:
    0 0 0 2px #0b0f1e,
    0 0 0 3px var(--glow-c),
    0 0 14px 3px color-mix(in srgb, var(--glow-c) 55%, transparent);
}

input:focus-visible + .dot {
  outline: 1px solid #cfe0ff;
  outline-offset: 5px;
}

@media (prefers-reduced-motion: reduce) {
  .dot {
    transition: none;
  }
}
</style>
