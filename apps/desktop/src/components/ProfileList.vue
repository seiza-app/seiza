<script setup lang="ts">
import type {
  ActiveSession,
  AppRule,
  OtherSitesLevel,
  ProfileSummary,
  SiteLevel,
  SiteRule,
  SiteSettings,
  Strictness,
  TimerEnd,
  TimerSettings,
} from '@lock-in/core';
import {
  endLock,
  maxProfileNameLength,
  newStarColor,
  otherSitesLevel,
  ownSiteDomain,
  redirectSettingsFor,
  siteLevels,
  starColorFor,
  waitLabel,
} from '@lock-in/core';
import { recipes } from '@lock-in/recipes';
import { computed, nextTick, ref, useId, useTemplateRef, watch } from 'vue';
import {
  addProfile,
  deleteProfiles,
  duplicateProfile,
  moveProfile,
  renameProfile,
  resetStarterProfiles,
  setProfileRedirect,
  setSiteSettings,
} from '../app';
import AppRulesEditor from './AppRulesEditor.vue';
import type { IconName } from './Icon.vue';
import Icon from './Icon.vue';
import LengthDial from './LengthDial.vue';
import NoSessionEditor from './NoSessionEditor.vue';
import NumberField from './NumberField.vue';
import PlanEditor from './PlanEditor.vue';
import RedirectEditor from './RedirectEditor.vue';
import Sheet from './Sheet.vue';
import SitesEditor from './SitesEditor.vue';
import StarColorPicker from './StarColorPicker.vue';
import Tile from './Tile.vue';
import TimerEditor from './TimerEditor.vue';

// Only for setting profiles up (prototypes/ui-clarity, C in the reticle look): star chips pick
// the profile to change, and its card holds what's changed most, its name, star color and length.
// The rest is in tiles that each open a drawer: Timer, Apps, Sites, Redirect, Plan and Manage,
// then No session, for how sites look between sessions. Everything the extension's settings have
// is here too. Sessions start from the Sky (SkyPage.vue), which keeps this page's purpose clear.
const props = defineProps<{
  profiles: ProfileSummary[];
  canHideApps: boolean;
  /** How many stars each profile has in the sky, by its id. */
  starCounts: Record<string, number>;
  session: ActiveSession | null;
  siteSettings: SiteSettings[];
}>();
const emit = defineEmits<{
  'set-timer': [profileId: string, timer: TimerSettings];
  'set-ask-goal': [profileId: string, on: boolean];
  'set-apps': [profileId: string, apps: AppRule[]];
  'set-sites': [profileId: string, sites: SiteRule[], otherSites: OtherSitesLevel];
  'set-plan': [profileId: string, plan: string];
  'set-star-color': [profileId: string, color: string];
  /** Runs an edit, showing what went wrong if it fails. */
  run: [action: () => Promise<void>];
}>();

const ids = useId();
const colorOf = (profile: ProfileSummary) => starColorFor(profile.id, profile.starColor);

// The profile being changed stays on one that exists: the one picked, or the first.
const pickedId = ref(props.profiles[0]?.id);
const profile = computed(() => props.profiles.find((p) => p.id === pickedId.value) ?? props.profiles[0]);
function pick(profileId: string) {
  pickedId.value = profileId;
  confirming.value = undefined;
}

// The chips are one radio group: the arrow keys move the pick, and only the picked chip is a
// tab stop.
const chips = useTemplateRef<HTMLElement>('chips');
async function chipKey(event: KeyboardEvent, index: number) {
  const count = props.profiles.length;
  const to: Record<string, number> = {
    ArrowRight: index + 1,
    ArrowDown: index + 1,
    ArrowLeft: index - 1,
    ArrowUp: index - 1,
    Home: 0,
    End: count - 1,
  };
  if (!(event.key in to)) return;
  event.preventDefault();
  const next = props.profiles[(to[event.key]! + count) % count];
  if (!next) return;
  pick(next.id);
  await nextTick();
  chips.value?.querySelector<HTMLElement>('[aria-checked="true"]')?.focus();
}

const running = computed(() => props.session?.profileId);
// During a Hard session, hidden parts can't be shown again.
const hard = computed(() => !!props.session && endLock(props.session, Date.now()) === 'hard');

// A new or copied profile is picked with its name ready to type over, once it's in the list.
const nameField = useTemplateRef<HTMLInputElement>('nameField');
const naming = ref<string>();
watch(
  [() => profile.value?.id, naming],
  async ([id, want]) => {
    if (!want || id !== want) return;
    naming.value = undefined;
    await nextTick();
    nameField.value?.focus();
    nameField.value?.select();
  },
  { flush: 'post' },
);
function editName(profileId: string) {
  pick(profileId);
  naming.value = profileId;
}
const create = () =>
  emit('run', async () =>
    // Only their colors matter for picking a new one.
    editName(await addProfile('New profile', newStarColor(props.profiles.map(colorOnly)))),
  );
const colorOnly = (p: ProfileSummary) => ({ id: p.id, name: p.name, sites: [], starColor: p.starColor ?? undefined });
function rename(target: ProfileSummary, event: Event) {
  const input = event.target as HTMLInputElement;
  emit('run', async () => {
    await renameProfile(target.id, input.value);
    // A blank name is ignored, so the saved one goes back in the field.
    if (!input.value.trim()) input.value = target.name;
  });
}

/** The longest timer, 6 hours, as in the app's core (timer.rs). */
const maxMinutes = 360;
/** The length while the ruler is being dragged, so the stepper follows along. */
const dragging = ref<number>();
const setMinutes = (target: ProfileSummary, minutes: number) =>
  emit('set-timer', target.id, { ...target.timer, minutes });

// The drawers, one open at a time.
type Drawer = 'timer' | 'apps' | 'sites' | 'redirect' | 'plan' | 'manage' | 'none';
const drawer = ref<Drawer>();
function closeDrawer() {
  drawer.value = undefined;
  confirming.value = undefined;
  managing.value = false;
}

// Each drawer opens with a line on what it's for.
const drawers = computed<Record<Drawer, { title: string; about: string }>>(() => {
  const name = profile.value?.name ?? 'this profile';
  return {
    timer: {
      title: 'Timer',
      about: `What happens when a ${name} session's timer is done, and how hard it is to end one early. Its length is on the profile's card.`,
    },
    apps: { title: 'Apps', about: `Apps to put out of the way while ${name} runs.` },
    sites: {
      title: 'Sites',
      about: `What happens to each site in your browser while ${name} runs, through Seiza's extension. Pick a level from a site's menu; each choice says what it does. Open a site for what Tamed hides, page rules and a time limit on each visit.`,
    },
    redirect: {
      title: 'Redirect',
      about: `When ${name} redirects a site, you land on a Seiza page first. Once its wait is up you can go on to the site with a short pass. The wait keeps counting if you leave the page to work.`,
    },
    plan: {
      title: 'Plan',
      about:
        "Decide now what you'll do when the urge comes. The redirect page shows your plan each time you reach for a redirected site.",
    },
    manage: {
      title: 'Manage',
      about: `Where ${name} sits in your list, and copying or deleting it. Its name, star color and length are on the profile's card.`,
    },
    none: {
      title: 'No session',
      about:
        "How sites look when no session is running, whichever profile you use. Tame a site all the time to keep its feeds hidden every day, or give each visit a time limit. During a session, its profile's settings apply instead.",
    },
  };
});

// What each tile shows it's set to now.
const ends: Record<TimerEnd, string> = {
  silent: 'Silent when done',
  gentle: 'A quiet note when done',
  alert: 'A sound when done',
};
const strictness: Record<Strictness, string> = { gentle: 'Gentle', medium: 'Medium', hard: 'Hard' };
const levelLabel = (level: SiteLevel) => siteLevels.find((l) => l.id === level)?.label ?? level;
const plural = (count: number, one: string, many: string) => `${count} ${count === 1 ? one : many}`;

function timerValue(p: ProfileSummary) {
  const { minutes, onEnd } = p.timer;
  return [
    minutes > 0 ? `${ends[onEnd]} · ${strictness[p.timer.strictness]} to end early` : 'No timer',
    p.askGoal && 'asks for a goal',
  ]
    .filter((part) => typeof part === 'string')
    .join(' · ');
}
function appsValue(p: ProfileSummary) {
  if (!p.apps.length) return 'None yet';
  const shown = p.apps
    .slice(0, 2)
    .map((app) => `${app.name} ${props.canHideApps && app.action === 'hide' ? 'hidden' : 'closed'}`);
  return [...shown, p.apps.length > 2 && `${p.apps.length - 2} more`]
    .filter((part) => typeof part === 'string')
    .join(' · ');
}
function sitesValue(p: ProfileSummary) {
  const others = otherSitesLevel(p);
  const set = p.sites.filter((site) => site.level !== others).length;
  const rest = levelLabel(others).toLowerCase();
  return set ? `${plural(set, 'site', 'sites')} · others ${rest}` : `Every site ${rest}`;
}
function redirectValue(p: ProfileSummary) {
  const { gate } = redirectSettingsFor({ id: '', name: '', sites: [], redirect: p.redirect ?? {} });
  const { wait } = gate;
  const first =
    wait.mode === 'escalating' ? 'Longer wait each try' : wait.seconds ? `Wait ${waitLabel(wait.seconds)}` : 'No wait';
  return `${first} · ${gate.passMinutes} min pass`;
}

const tiles = computed<{ id: Drawer; icon: IconName; label: string; value: string }[]>(() => {
  const p = profile.value;
  if (!p) return [];
  return [
    { id: 'timer', icon: 'clock', label: 'Timer', value: timerValue(p) },
    { id: 'apps', icon: 'apps', label: 'Apps', value: appsValue(p) },
    { id: 'sites', icon: 'globe', label: 'Sites', value: sitesValue(p) },
    { id: 'redirect', icon: 'turn', label: 'Redirect', value: redirectValue(p) },
    { id: 'plan', icon: 'plan', label: 'Plan', value: p.plan.trim() || 'None yet' },
    { id: 'manage', icon: 'profiles', label: 'Manage', value: 'Order, duplicate, delete' },
  ];
});

const siteName = (recipeId: string) =>
  recipes.find((recipe) => recipe.id === recipeId)?.name ?? ownSiteDomain(recipeId) ?? recipeId;
const noSessionValue = computed(() => {
  const set = props.siteSettings.filter((site) => site.allTheTime || site.limit);
  const shown = set.slice(0, 2).map((site) =>
    [siteName(site.recipeId), [site.allTheTime && 'tamed', site.limit && `${site.limit.minutes} min a visit`]]
      .flat()
      .filter((part) => typeof part === 'string')
      .join(' '),
  );
  const parts = [...shown, set.length > 2 && `${set.length - 2} more`].filter((part) => typeof part === 'string');
  return `How sites look between sessions · ${parts.length ? parts.join(' · ') : 'all left as they are'}`;
});

// Deleting one profile, deleting several and Reset all ask once more first, spelled out.
const confirming = ref<'delete' | 'several' | 'reset'>();
const canDelete = (profileId: string) => profileId !== running.value && props.profiles.length > 1;
function remove(profileId: string) {
  closeDrawer();
  emit('run', () => deleteProfiles([profileId]));
}
const duplicate = (profileId: string) => {
  closeDrawer();
  emit('run', async () => editName(await duplicateProfile(profileId)));
};
function reset() {
  confirming.value = undefined;
  emit('run', resetStarterProfiles);
}

// Deleting several at once, in the Manage drawer: a tick box for each profile.
const managing = ref(false);
const picked = ref<string[]>([]);
const keepsOne = computed(() => picked.value.length < props.profiles.length);
function startManaging() {
  managing.value = true;
  picked.value = [];
  confirming.value = undefined;
}
function deletePicked() {
  const gone = picked.value;
  picked.value = [];
  confirming.value = undefined;
  if (profile.value && gone.includes(profile.value.id)) closeDrawer();
  emit('run', () => deleteProfiles(gone));
}

function summary(p: ProfileSummary): string {
  const { minutes } = p.timer;
  const others = otherSitesLevel(p);
  const sites = p.sites.filter((site) => site.level !== others).length;
  return [
    minutes > 0 ? `${minutes} min · ${strictness[p.timer.strictness]}` : 'No timer',
    p.apps.length > 0 && plural(p.apps.length, 'app', 'apps'),
    sites > 0 && plural(sites, 'site', 'sites'),
    others !== 'allowed' && `every other site ${others}`,
  ]
    .filter((part) => typeof part === 'string')
    .join(' · ');
}
</script>

<template>
  <section class="profiles" aria-label="Profiles">
    <div v-if="profile" class="area" data-tour="profiles">
      <div class="chip-row">
        <div ref="chips" class="chips" role="radiogroup" aria-label="Profile to change">
          <button
            v-for="(p, index) in profiles"
            :key="p.id"
            class="card chip"
            :class="{ on: p.id === profile.id }"
            type="button"
            role="radio"
            :aria-checked="p.id === profile.id"
            :tabindex="p.id === profile.id ? 0 : -1"
            :style="{ '--c': colorOf(p) }"
            @click="pick(p.id)"
            @keydown="chipKey($event, index)"
          >
            <span class="dot" aria-hidden="true" />{{ p.name }}
          </button>
        </div>
        <button class="card chip add" type="button" @click="create"><Icon name="plus" />New</button>
      </div>

      <div class="card quick" :style="{ '--c': colorOf(profile) }">
        <div class="qrow">
          <label :for="`${ids}-name`">Name</label>
          <!-- A field can't draw the frame's corner ticks itself, so a label around it does. -->
          <label class="card box">
            <input
              :id="`${ids}-name`"
              ref="nameField"
              :key="profile.id"
              :value="profile.name"
              :maxlength="maxProfileNameLength"
              aria-label="Profile name"
              @change="rename(profile, $event)"
              @keydown.enter="($event.target as HTMLInputElement).blur()"
            />
          </label>
        </div>
        <div class="qrow">
          <span aria-hidden="true">Star color</span>
          <StarColorPicker
            :color="colorOf(profile)"
            :profile-name="profile.name"
            @update:color="emit('set-star-color', profile.id, $event)"
          />
        </div>
        <div class="qrow">
          <span aria-hidden="true">Length</span>
          <NumberField
            label="Timer length in minutes"
            unit="min"
            :min="0"
            :max="maxMinutes"
            :step="5"
            :model-value="dragging ?? profile.timer.minutes"
            @update:model-value="setMinutes(profile, $event)"
          />
        </div>
        <LengthDial
          label="Timer length"
          :max="maxMinutes"
          :model-value="profile.timer.minutes"
          @update:model-value="setMinutes(profile, $event)"
          @preview="dragging = $event"
        />
        <p class="help">
          Drag the ruler or click a spot on it. 0 for no timer. Either way, the session runs until you end it.
        </p>
        <p class="mono stars-line">
          <b>{{ String(starCounts[profile.id] ?? 0).padStart(2, '0') }}</b>
          {{ starCounts[profile.id] === 1 ? 'star' : 'stars' }} · Sessions start from the Sky
        </p>
      </div>

      <p class="mono section-label">More for {{ profile.name }}</p>
      <div class="tiles">
        <Tile
          v-for="tile in tiles"
          :key="tile.id"
          :icon="tile.icon"
          :label="tile.label"
          :value="tile.value"
          @click="drawer = tile.id"
        />
      </div>
    </div>

    <p class="mono section-label">Every profile</p>
    <div class="tiles">
      <Tile icon="moon" label="No session" :value="noSessionValue" wide @click="drawer = 'none'" />
    </div>

    <p class="help foot">Everything here is kept in step with the browser extension, so it can be changed in either.</p>

    <Sheet
      v-if="drawer && profile"
      :title="drawers[drawer].title"
      :owner="drawer === 'none' ? undefined : { name: profile.name, color: colorOf(profile) }"
      :about="drawers[drawer].about"
      @close="closeDrawer"
    >
      <TimerEditor
        v-if="drawer === 'timer'"
        :timer="profile.timer"
        :ask-goal="profile.askGoal"
        @update:timer="emit('set-timer', profile.id, $event)"
        @update:ask-goal="emit('set-ask-goal', profile.id, $event)"
      />
      <AppRulesEditor
        v-else-if="drawer === 'apps'"
        :apps="profile.apps"
        :can-hide="canHideApps"
        @update:apps="emit('set-apps', profile.id, $event)"
      />
      <SitesEditor
        v-else-if="drawer === 'sites'"
        :sites="profile.sites"
        :other-sites="otherSitesLevel(profile)"
        :profile-name="profile.name"
        @update="(sites, others) => emit('set-sites', profile!.id, sites, others)"
      />
      <RedirectEditor
        v-else-if="drawer === 'redirect'"
        :redirect="profile.redirect"
        @update="(gate, links) => emit('run', () => setProfileRedirect(profile!.id, gate, links))"
      />
      <PlanEditor
        v-else-if="drawer === 'plan'"
        :plan="profile.plan"
        @update:plan="emit('set-plan', profile.id, $event)"
      />
      <NoSessionEditor
        v-else-if="drawer === 'none'"
        :settings="siteSettings"
        :profiles="profiles"
        :locked="hard"
        @update="(settings) => emit('run', () => setSiteSettings(settings))"
      />

      <div v-else-if="!managing" class="manage">
        <div class="field">
          <div class="line">
            Order
            <span class="keys">
              <button
                class="key"
                type="button"
                :disabled="profiles[0]?.id === profile.id"
                @click="emit('run', () => moveProfile(profile!.id, -1))"
              >
                Move up
              </button>
              <button
                class="key"
                type="button"
                :disabled="profiles[profiles.length - 1]?.id === profile.id"
                @click="emit('run', () => moveProfile(profile!.id, 1))"
              >
                Move down
              </button>
            </span>
          </div>
          <p class="help">The order profiles show in, here and on the Sky.</p>
        </div>

        <div class="field">
          <div class="keys">
            <button class="key" type="button" @click="duplicate(profile.id)">Duplicate {{ profile.name }}</button>
          </div>
          <p class="help">Makes a copy to change, with all the same settings.</p>
        </div>

        <div class="field">
          <div v-if="confirming !== 'delete'" class="keys">
            <button class="key danger" type="button" :disabled="!canDelete(profile.id)" @click="confirming = 'delete'">
              Delete {{ profile.name }}…
            </button>
          </div>
          <div v-else class="keys confirm" role="alert">
            <span>Delete {{ profile.name }}? Its stars stay in your sky.</span>
            <button class="key" type="button" @click="confirming = undefined">Keep it</button>
            <button class="key danger" type="button" @click="remove(profile.id)">Yes, delete</button>
          </div>
          <p v-if="profile.id === running" class="help">It's running now, so it can't be deleted.</p>
          <p v-else-if="profiles.length < 2" class="help">It's your only profile, and at least one always stays.</p>
          <p v-else class="help">Asks first. Its stars stay in your sky.</p>
        </div>

        <div class="field">
          <div class="keys">
            <button class="key" type="button" :disabled="profiles.length < 2" @click="startManaging">
              Delete several…
            </button>
          </div>
          <p class="help">Tick the profiles you don't use any more to delete them together.</p>
        </div>

        <div class="field">
          <div v-if="confirming !== 'reset'" class="keys">
            <button class="key" type="button" @click="confirming = 'reset'">Reset starter profiles…</button>
          </div>
          <div v-else class="keys confirm" role="alert">
            <span>Put Writing, Deep Work and Wind Down back the way they shipped? Your own profiles are kept.</span>
            <button class="key" type="button" @click="confirming = undefined">Cancel</button>
            <button class="key danger" type="button" @click="reset">Yes, reset</button>
          </div>
          <p class="help">
            Puts Writing, Deep Work and Wind Down back the way they shipped. Your own profiles are kept.
          </p>
        </div>
      </div>

      <div v-else class="manage">
        <p class="help">
          Tick the profiles you don't use any more to delete them together. The running profile can't be deleted, and at
          least one profile always stays.
        </p>
        <ul class="several">
          <li v-for="p in profiles" :key="p.id">
            <label class="pick" :style="{ '--c': colorOf(p) }">
              <input
                v-model="picked"
                type="checkbox"
                :value="p.id"
                :disabled="p.id === running"
                :aria-label="`Select ${p.name}`"
              />
              <span class="dot" aria-hidden="true" />
              <span class="what">
                <b>{{ p.name }}</b>
                <span class="sub">{{ p.id === running ? 'Running now' : summary(p) }}</span>
              </span>
            </label>
          </li>
        </ul>
        <div v-if="confirming !== 'several'" class="keys">
          <button class="key" type="button" @click="picked = profiles.filter((p) => p.id !== running).map((p) => p.id)">
            Select all
          </button>
          <button class="key" type="button" :disabled="!picked.length" @click="picked = []">Clear</button>
          <button
            class="key danger"
            type="button"
            :disabled="!picked.length || !keepsOne"
            @click="confirming = 'several'"
          >
            Delete {{ picked.length || '' }}
          </button>
          <button class="key" type="button" @click="managing = false">Back</button>
        </div>
        <div v-else class="keys confirm" role="alert">
          <span> Delete {{ plural(picked.length, 'profile', 'profiles') }}? Their stars stay in your sky. </span>
          <button class="key" type="button" @click="confirming = undefined">Cancel</button>
          <button class="key danger" type="button" @click="deletePicked">Yes, delete</button>
        </div>
        <p v-if="!keepsOne" class="help">At least one profile has to stay. Untick one to delete the rest.</p>
      </div>
    </Sheet>
  </section>
</template>

<style scoped>
.chip-row {
  display: flex;
  align-items: flex-start;
  gap: 6px;
  margin: 0 0 12px;
}

.chips {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  min-width: 0;
}

/* A star chip, as on the Sky (LaunchDock.vue): corners lit in the profile's color when it's
   picked, and its star aglow. */
.chip {
  --t: rgb(185 204 255 / 0.4);
  --tl: 5px;
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 5px 11px;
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

.chip.add {
  flex: none;
  color: var(--act);
}

.chip.add .icon {
  width: 12px;
  height: 12px;
}

/* The profile's card: what's changed most, always in view. */
.quick {
  display: grid;
  gap: 10px;
  padding: 12px 14px;
}

.qrow {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  font-size: 14px;
}

.box {
  display: flex;
  width: 200px;
  min-width: 0;
}

.box input {
  flex: 1;
  min-width: 0;
  padding: 6px 10px;
  border: 0;
  outline: 0;
  background: none;
  color: var(--starlight);
  font: inherit;
  font-size: 13.5px;
}

.help {
  margin: 0;
  color: var(--dim);
  font-size: 12px;
  line-height: 1.45;
}

.quick .help {
  margin-top: -4px;
}

.stars-line {
  margin: 0;
}

.stars-line b {
  color: var(--c);
}

/* A tile's value is kept to two lines, so a long plan doesn't stretch its row. */
.tiles :deep(.value) {
  display: -webkit-box;
  overflow: hidden;
  -webkit-box-orient: vertical;
  -webkit-line-clamp: 2;
}

.foot {
  margin-top: 14px;
  text-shadow: 0 0 8px rgb(8 11 22 / 0.9);
}

/* The Manage drawer. */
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

.keys {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
}

.confirm span {
  flex-basis: 100%;
  color: var(--starlight);
  font-size: 13px;
}

.manage > .help {
  margin-bottom: 8px;
}

.several {
  display: grid;
  margin: 0 0 12px;
  padding: 0;
  list-style: none;
}

.several li {
  border-bottom: 1px solid var(--line);
}

.pick {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px 0;
  cursor: pointer;
}

.pick:has(input:disabled) {
  cursor: default;
}

.pick input {
  accent-color: var(--act);
}

.what {
  display: grid;
  min-width: 0;
}

.what b {
  font-size: 14px;
  font-weight: 500;
}

.sub {
  overflow: hidden;
  color: var(--faint);
  font-size: 11.5px;
  text-overflow: ellipsis;
  white-space: nowrap;
}
</style>
