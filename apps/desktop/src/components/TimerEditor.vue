<script setup lang="ts">
import type { Strictness, TimerEnd, TimerSettings } from '@lock-in/core';
import SegmentedControl from './SegmentedControl.vue';
import ToggleSwitch from './ToggleSwitch.vue';

// A profile's Timer drawer: what happens when its timer is done, how hard it is to end a session
// early, and whether starting one asks for a goal. The length itself is on the profile's card
// (ProfileList.vue), since it's what gets changed most.
const props = defineProps<{ timer: TimerSettings; askGoal: boolean }>();
const emit = defineEmits<{ 'update:timer': [timer: TimerSettings]; 'update:askGoal': [on: boolean] }>();

// Each choice spells out what it does, on its button and in the line under it, so nothing depends
// on hovering (which a touch screen can't do).
const endOptions: { id: TimerEnd; label: string; detail: string; help: string }[] = [
  { id: 'silent', label: 'Nothing', detail: 'silent', help: 'Nothing happens when the timer is done.' },
  { id: 'gentle', label: 'Quiet', detail: 'notification', help: 'A quiet notification when the timer is done.' },
  {
    id: 'alert',
    label: 'Sound',
    detail: 'with sound',
    help: 'A notification and a sound when the timer is done.',
  },
];

const strictnessOptions: { id: Strictness; label: string; detail: string; help: string }[] = [
  {
    id: 'gentle',
    label: 'Gentle',
    detail: 'a short pause',
    help: 'Ending before the timer is done just asks you to wait a moment.',
  },
  {
    id: 'medium',
    label: 'Medium',
    detail: 'type some text',
    help: 'Ending before the timer is done means typing out some random text first.',
  },
  {
    id: 'hard',
    label: 'Hard',
    detail: 'a pass only',
    help: "The session can't end before the timer is done without an emergency pass (in Settings › Sessions).",
  },
];

const helpFor = <T extends string>(options: { id: T; help: string }[], id: T) =>
  options.find((option) => option.id === id)?.help;

function save(patch: Partial<TimerSettings>) {
  emit('update:timer', { ...props.timer, ...patch });
}
</script>

<template>
  <div class="editor">
    <template v-if="timer.minutes > 0">
      <div class="field">
        <div class="line">When it's done</div>
        <SegmentedControl
          label="When the timer is done"
          :options="endOptions"
          :model-value="timer.onEnd"
          @update:model-value="save({ onEnd: $event })"
        />
        <p class="help" aria-live="polite">{{ helpFor(endOptions, timer.onEnd) }}</p>
      </div>

      <div class="field">
        <div class="line">Ending early</div>
        <SegmentedControl
          label="Ending the session before the timer is done"
          :options="strictnessOptions"
          :model-value="timer.strictness"
          @update:model-value="save({ strictness: $event })"
        />
        <p class="help" aria-live="polite">{{ helpFor(strictnessOptions, timer.strictness) }}</p>
        <p class="help">Once the timer is done, any session ends with one click.</p>
      </div>

      <div class="field">
        <ToggleSwitch
          label="Show time since done"
          :model-value="timer.showSinceDone"
          @update:model-value="save({ showSinceDone: $event })"
        />
        <p class="help">Shows "Done · 37 min ago" instead of just "Done", so you can see how long extra you worked.</p>
      </div>
    </template>
    <!-- With no timer there's nothing to be done, and nothing locks ending a session (endLock). -->
    <div v-else class="field">
      <p class="help">
        With no timer, a session ends with one click whenever you like. Give this profile a length to choose what
        happens when it's done and how hard it is to end early.
      </p>
    </div>

    <div class="field">
      <ToggleSwitch
        label="Ask for a goal"
        :model-value="askGoal"
        @update:model-value="emit('update:askGoal', $event)"
      />
      <p class="help">
        Starting a session from the Sky asks for one line on what you'll get done, which you can skip. Afterwards, the
        Sky asks "Did you do it?", and Your week counts how it went.
      </p>
    </div>
  </div>
</template>

<style scoped>
.field {
  display: grid;
  gap: 6px;
  padding: 12px 0;
  border-top: 1px solid var(--line);
}

.field:first-child {
  padding-top: 0;
  border-top: 0;
}

.line {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  font-size: 14px;
}

.field :deep(.toggle) {
  font-size: 14px;
}

.help {
  margin: 0;
  color: var(--dim);
  font-size: 12px;
  line-height: 1.45;
}
</style>
