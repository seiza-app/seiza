<script setup lang="ts">
import type { GateSettings, GateWait, PassExpiry, Profile, SavedLink } from '@lock-in/core';
import { defaultWaits, parseHttpUrl, redirectSettingsFor, waitLabel } from '@lock-in/core';
import { computed, ref } from 'vue';
import Icon from './Icon.vue';
import NumberField from './NumberField.vue';
import SegmentedControl from './SegmentedControl.vue';
import ToggleSwitch from './ToggleSwitch.vue';

// A profile's Redirect drawer: how its redirect page lets you through to a redirected site, the
// same settings as the extension's (RedirectSection.vue): the wait, a reason, the pass and what
// happens when it runs out, and links to somewhere better to be. The if-then plan it shows is in
// Plan, and what the page is for is in the drawer's opening line.
const props = defineProps<{ redirect: Profile['redirect'] | null }>();
const emit = defineEmits<{ update: [gate: GateSettings, links: SavedLink[]] }>();

const settings = computed(() => redirectSettingsFor({ id: '', name: '', sites: [], redirect: props.redirect ?? {} }));
const gate = computed(() => settings.value.gate);

const saveGate = (patch: Partial<GateSettings>) => emit('update', { ...gate.value, ...patch }, settings.value.links);
const saveWait = (patch: Partial<GateWait>) => saveGate({ wait: { ...gate.value.wait, ...patch } as GateWait });

const waitOptions = [
  { id: 'fixed', label: 'The same every time' },
  { id: 'escalating', label: 'Longer each try' },
] as const satisfies { id: GateWait['mode']; label: string }[];
const expiryOptions: { id: PassExpiry; label: string; help: string }[] = [
  {
    id: 'pause',
    label: 'Pause the tab',
    help: 'A cover goes over the tab until you choose to keep going or close it.',
  },
  { id: 'redirect', label: 'Send it back', help: 'The tab goes back to the redirect page.' },
  { id: 'nothing', label: 'Leave it open', help: 'The tab stays open; new visits are redirected again.' },
];

const waitHelp = computed(() => {
  const wait = gate.value.wait;
  if (wait.mode === 'escalating') return 'Starts short and grows with every visit to the same site today.';
  if (wait.seconds === 0) return 'No wait: the page just asks if you still want the site.';
  return `The page says "Focus for ${waitLabel(wait.seconds)} first". A few seconds works too, for a short pause.`;
});

const linkTitle = ref('');
const linkUrl = ref('');
const linkError = ref('');
function addLink() {
  const raw = linkUrl.value.trim();
  const url = parseHttpUrl(raw) ?? parseHttpUrl(`https://${raw}`);
  if (!raw || !url || !url.hostname.includes('.')) {
    linkError.value = 'Use a web address, like docs.google.com/…';
    return;
  }
  const link = { id: crypto.randomUUID(), title: linkTitle.value.trim() || url.hostname, url: url.href };
  emit('update', gate.value, [...settings.value.links, link]);
  linkTitle.value = '';
  linkUrl.value = '';
  linkError.value = '';
}
const removeLink = (id: string) =>
  emit(
    'update',
    gate.value,
    settings.value.links.filter((link) => link.id !== id),
  );
</script>

<template>
  <div class="editor">
    <div class="field">
      <div class="line">Wait before going on</div>
      <SegmentedControl
        label="Wait before going on"
        :options="waitOptions"
        :model-value="gate.wait.mode"
        @update:model-value="saveGate({ wait: { ...defaultWaits[$event] } })"
      />
      <div v-if="gate.wait.mode === 'fixed'" class="line sub">
        Wait
        <NumberField
          label="Wait in seconds"
          unit="sec"
          :min="0"
          :max="600"
          :step="5"
          :model-value="gate.wait.seconds"
          @update:model-value="saveWait({ seconds: $event })"
        />
      </div>
      <template v-else>
        <div class="line sub">
          First try today
          <NumberField
            label="First wait in seconds"
            unit="sec"
            :min="0"
            :max="600"
            :step="5"
            :model-value="gate.wait.startSeconds"
            @update:model-value="saveWait({ startSeconds: $event })"
          />
        </div>
        <div class="line sub">
          Add for each try after
          <NumberField
            label="Seconds added per try"
            unit="sec"
            :min="0"
            :max="600"
            :step="5"
            :model-value="gate.wait.stepSeconds"
            @update:model-value="saveWait({ stepSeconds: $event })"
          />
        </div>
        <div class="line sub">
          Never longer than
          <NumberField
            label="Longest wait in seconds"
            unit="sec"
            :min="0"
            :max="600"
            :step="5"
            :model-value="gate.wait.maxSeconds"
            @update:model-value="saveWait({ maxSeconds: $event })"
          />
        </div>
      </template>
      <p class="help">{{ waitHelp }}</p>
    </div>

    <div class="field">
      <ToggleSwitch
        label="Ask for a reason to go on"
        :model-value="gate.requireReason"
        @update:model-value="saveGate({ requireReason: $event })"
      />
      <p class="help">The page asks what you came for, and you can't go on until you answer.</p>
    </div>

    <div class="field">
      <div class="line">
        Pass length
        <NumberField
          label="Pass length in minutes"
          unit="min"
          :min="1"
          :max="120"
          :model-value="gate.passMinutes"
          @update:model-value="saveGate({ passMinutes: $event })"
        />
      </div>
      <p class="help">How long the site stays open after you go on to it. Other redirected sites stay redirected.</p>
    </div>

    <div class="field">
      <div class="line">When a pass runs out</div>
      <SegmentedControl
        label="When a pass runs out"
        :options="expiryOptions"
        :model-value="gate.onPassExpiry"
        @update:model-value="saveGate({ onPassExpiry: $event })"
      />
      <p class="help">{{ expiryOptions.find((option) => option.id === gate.onPassExpiry)?.help }}</p>
    </div>

    <div class="field">
      <div class="line">Your links</div>
      <p class="help">
        Places you'd rather be, like the draft you're meant to be writing. They show up as buttons on the redirect page.
      </p>
      <ul v-if="settings.links.length" class="links">
        <li v-for="link in settings.links" :key="link.id">
          <span class="link">
            <b>{{ link.title }}</b>
            <span class="url">{{ link.url }}</span>
          </span>
          <button class="key" type="button" :aria-label="`Remove ${link.title}`" @click="removeLink(link.id)">
            Remove
          </button>
        </li>
      </ul>
      <!-- Fields can't draw the frame's corner ticks themselves, so labels around them do. -->
      <form class="add" @submit.prevent="addLink">
        <label class="card box">
          <input v-model="linkTitle" maxlength="100" placeholder="Name (optional)" aria-label="Link name" />
        </label>
        <label class="card box">
          <input v-model="linkUrl" placeholder="docs.google.com/…" aria-label="Link address" />
        </label>
        <button class="key" type="submit" :disabled="!linkUrl.trim()"><Icon name="plus" />Add link</button>
      </form>
      <p v-if="linkError" class="problem" role="alert">{{ linkError }}</p>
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

.line.sub {
  padding-left: 12px;
  color: var(--dim);
  font-size: 13px;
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

.links {
  display: grid;
  margin: 0;
  padding: 0;
  list-style: none;
}

.links li {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  min-width: 0;
  padding: 8px 0;
  border-bottom: 1px solid var(--line);
}

.link {
  display: grid;
  min-width: 0;
  font-size: 13.5px;
}

.link b {
  font-weight: 500;
}

.url {
  overflow: hidden;
  color: var(--faint);
  font-size: 11.5px;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.add {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.box {
  display: flex;
  flex: 1 1 120px;
  min-width: 0;
}

input {
  flex: 1;
  min-width: 0;
  padding: 7px 10px;
  border: 0;
  outline: 0;
  background: none;
  color: var(--starlight);
  font: inherit;
  font-size: 13.5px;
}

input::placeholder {
  color: var(--faint);
}

.problem {
  margin: 0;
  color: #ffb3a8;
  font-size: 12px;
}
</style>
