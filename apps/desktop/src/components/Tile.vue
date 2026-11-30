<script setup lang="ts">
import Icon, { type IconName } from './Icon.vue';

// A tile that opens a drawer (Sheet.vue): an icon, a name, and what it's set to now, with lit
// corners that close in on hover and a caret that says it opens. One that does something else
// right away, like starting the tour, says `opens: false` and has no caret.
withDefaults(defineProps<{ icon: IconName; label: string; value?: string; wide?: boolean; opens?: boolean }>(), {
  value: undefined,
  opens: true,
});
</script>

<template>
  <button class="card tile" :class="{ wide }" type="button" :aria-haspopup="opens ? 'dialog' : undefined">
    <span class="label"><Icon :name="icon" />{{ label }}</span>
    <span v-if="value || $slots.default" class="value"
      ><slot>{{ value }}</slot></span
    >
    <span v-if="opens" class="caret" aria-hidden="true">›</span>
  </button>
</template>

<style scoped>
.tile {
  display: grid;
  align-content: start;
  gap: 3px;
  min-height: 76px;
  padding: 11px 26px 11px 12px;
  background: none;
  text-align: left;
}

.tile::before {
  background-color: rgb(8 11 22 / 0.8);
}

.tile.wide {
  grid-column: 1 / -1;
  min-height: 0;
}

.label {
  display: flex;
  align-items: center;
  gap: 7px;
  color: var(--starlight);
  font-size: 14px;
  font-weight: 500;
}

.label .icon {
  color: var(--act);
}

.value {
  color: var(--dim);
  font-size: 12px;
  line-height: 1.35;
}

.caret {
  position: absolute;
  top: 7px;
  right: 12px;
  font-size: 19px;
  line-height: 1;
  opacity: 0.75;
}

.tile:hover .caret {
  opacity: 1;
  translate: 2px 0;
}
</style>
