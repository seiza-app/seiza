<script setup lang="ts">
import type { ProfileSummary } from '@lock-in/core';
import { maxGoalLength, starColorFor } from '@lock-in/core';
import { computed, nextTick, ref, useTemplateRef, watch } from 'vue';
import Icon from './Icon.vue';

// Starting a session, along the bottom of the sky: pick a profile from its star chips, each with
// its timer, then one Start button in that profile's star color, which glides to the next one's
// as you pick (PLAN §5, the Sky page). It opens on the profile used last. This is the only place
// the window starts sessions. A profile that asks for a goal (PLAN §7) turns the frame into one
// line for it first, which can be left empty.
const props = defineProps<{ profiles: ProfileSummary[]; lastProfileId?: string }>();
const emit = defineEmits<{ start: [profileId: string, goal?: string] }>();

const pickedId = ref(props.lastProfileId);
// The pick stays on a profile that exists: the last one used, or the first.
const picked = computed(
  () =>
    props.profiles.find((p) => p.id === pickedId.value) ??
    props.profiles.find((p) => p.id === props.lastProfileId) ??
    props.profiles[0],
);
watch(
  () => props.lastProfileId,
  (id) => (pickedId.value = id),
);
const colorOf = (profile: ProfileSummary) => starColorFor(profile.id, profile.starColor);

/** A chip's timer, short: "45m", "1h", "1h30", or ∞ for none. */
function shortTime(minutes: number) {
  if (minutes <= 0) return '∞';
  if (minutes < 60) return `${minutes}m`;
  const rest = minutes % 60;
  return `${Math.floor(minutes / 60)}h${rest ? String(rest).padStart(2, '0') : ''}`;
}
/** The Start button's timer, spelled out. */
function longTime(minutes: number) {
  if (minutes <= 0) return 'No timer';
  if (minutes < 60) return `${minutes} min`;
  const rest = minutes % 60;
  return `${Math.floor(minutes / 60)} h${rest ? ` ${rest} min` : ''}`;
}

const asking = ref<ProfileSummary>();
const goal = ref('');
const goalField = useTemplateRef<HTMLInputElement>('goalField');

async function go() {
  const profile = picked.value;
  if (!profile) return;
  if (!profile.askGoal) {
    emit('start', profile.id);
    return;
  }
  goal.value = '';
  asking.value = profile;
  await nextTick();
  goalField.value?.focus();
}

function start() {
  if (!asking.value) return;
  emit('start', asking.value.id, goal.value.trim() || undefined);
  asking.value = undefined;
}
</script>

<template>
  <section class="dock" aria-labelledby="start-a-session" data-tour="start">
    <span id="start-a-session" class="label mono">Start a session</span>
    <form
      v-if="asking"
      class="card goal"
      :style="{ '--c': colorOf(asking) }"
      @submit.prevent="start"
      @keydown.esc="asking = undefined"
    >
      <label class="ask" for="session-goal">
        <span class="dot" aria-hidden="true" /><b>{{ asking.name }}</b> · What will you get done?
      </label>
      <!-- An input can't draw the frame's corner ticks itself, so a label around it does. -->
      <label class="card box">
        <input
          id="session-goal"
          ref="goalField"
          v-model="goal"
          :maxlength="maxGoalLength"
          placeholder="One thing, like “Draft the intro”"
        />
      </label>
      <span class="choices">
        <button class="key" type="button" @click="asking = undefined">‹ Back</button>
        <button class="key primary" type="submit">
          <Icon name="play" />{{ goal.trim() ? 'Start' : 'Start without a goal' }}
        </button>
      </span>
    </form>
    <div v-else-if="picked" class="card pick">
      <div class="chips" role="radiogroup" aria-label="Profile to start">
        <button
          v-for="profile in profiles"
          :key="profile.id"
          class="card chip"
          :class="{ on: profile.id === picked.id }"
          type="button"
          role="radio"
          :aria-checked="profile.id === picked.id"
          :style="{ '--c': colorOf(profile) }"
          @click="pickedId = profile.id"
        >
          <span class="dot" aria-hidden="true" />{{ profile.name }}
          <span
            class="time"
            :class="{ forever: profile.timer.minutes <= 0 }"
            :title="profile.timer.minutes <= 0 ? 'No timer' : undefined"
            >{{ shortTime(profile.timer.minutes) }}</span
          >
        </button>
      </div>
      <button class="card go" type="button" :style="{ '--pick': colorOf(picked) }" @click="go">
        <span class="what">
          <Icon name="play" />Start
          <Transition name="swap" mode="out-in">
            <b :key="picked.id">{{ picked.name }}</b>
          </Transition>
        </span>
        <Transition name="swap" mode="out-in">
          <span :key="picked.id" class="length mono">{{ longTime(picked.timer.minutes) }}</span>
        </Transition>
      </button>
    </div>
  </section>
</template>

<style scoped>
/* The Start button's color, registered so it can glide from one profile's star to the next. */
@property --pick {
  syntax: '<color>';
  inherits: true;
  initial-value: #f5c86b;
}

.dock {
  display: grid;
  gap: 8px;
}

.label {
  margin: 0 2px;
  text-shadow: 0 0 8px rgb(8 11 22 / 0.9);
}

.pick {
  display: grid;
  gap: 10px;
  padding: 10px;
}

.chips {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

/* A star chip: corners lit in the profile's color when it's picked, and its star aglow. */
.chip {
  --t: rgb(185 204 255 / 0.4);
  --tl: 5px;
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 5px 10px;
  background: none;
  color: #d3d9ec;
  font-size: 12.5px;
}

.chip::before {
  border-radius: 3px;
  background-color: rgb(8 11 22 / 0.8);
}

.chip.on {
  --t: var(--c);
  color: var(--starlight);
  font-weight: 600;
}

.chip.on::before {
  border-color: color-mix(in srgb, var(--c) 30%, transparent);
  background-color: color-mix(in srgb, var(--c) 9%, rgb(8 11 22 / 0.8));
}

.chip.on .dot {
  box-shadow:
    0 0 4px 1px var(--c),
    0 0 12px 3px color-mix(in srgb, var(--c) 45%, transparent);
}

.time {
  color: var(--dim);
  font: 400 11px var(--mono);
}

.time.forever {
  font-size: 13px;
  line-height: 1;
}

.go {
  --t: var(--pick);
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  padding: 10px 14px;
  background: none;
  font-size: 14px;
  transition: --pick 700ms var(--ease);
}

.go::before {
  border-color: color-mix(in srgb, var(--pick) 35%, transparent);
  background-color: color-mix(in srgb, var(--pick) 9%, rgb(8 11 22 / 0.6));
  transition:
    --pick 700ms var(--ease),
    --t 350ms,
    --tl 350ms var(--ease);
}

.go:hover {
  --t: var(--pick);
}

.go:hover::before {
  border-color: color-mix(in srgb, var(--pick) 50%, transparent);
  background-color: color-mix(in srgb, var(--pick) 16%, rgb(8 11 22 / 0.6));
}

.go:active {
  scale: 0.99;
}

.what {
  display: inline-flex;
  align-items: center;
  gap: 8px;
}

.what .icon {
  color: var(--pick);
}

.what b {
  font-weight: 600;
}

.length {
  color: var(--dim);
  font-size: 11.5px;
}

.swap-enter-active {
  transition:
    opacity 350ms var(--ease),
    translate 350ms var(--ease);
}

.swap-leave-active {
  transition: opacity 120ms;
}

.swap-enter-from {
  opacity: 0;
  translate: 0 3px;
}

.swap-leave-to {
  opacity: 0;
}

/* The goal for a profile that asks for one, in place of the chips. */
.goal {
  display: grid;
  gap: 8px;
  padding: 12px 10px 10px;
}

.ask {
  display: flex;
  align-items: center;
  gap: 6px;
  color: var(--dim);
  font-size: 13px;
}

.ask b {
  color: var(--starlight);
  font-weight: 600;
}

.box {
  display: flex;
}

.box input {
  flex: 1;
  min-width: 0;
  padding: 8px 10px;
  border: 0;
  outline: 0;
  background: none;
  color: var(--starlight);
  font: inherit;
  font-size: 13.5px;
}

.choices {
  display: flex;
  justify-content: space-between;
  gap: 8px;
}

@media (prefers-reduced-motion: reduce) {
  .go,
  .go::before {
    transition: none;
  }
}
</style>
