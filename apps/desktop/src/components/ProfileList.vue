<script setup lang="ts">
import type {
  ActiveSession,
  AppRule,
  OtherSitesLevel,
  ProfileSummary,
  SiteRule,
  SiteSettings,
  Strictness,
  TimerSettings,
} from '@lock-in/core';
import { endLock, maxProfileNameLength, newStarColor, otherSitesLevel, starColorFor } from '@lock-in/core';
import { computed, nextTick, ref } from 'vue';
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
import NoSessionEditor from './NoSessionEditor.vue';
import PlanEditor from './PlanEditor.vue';
import RedirectEditor from './RedirectEditor.vue';
import SitesEditor from './SitesEditor.vue';
import StarColorPicker from './StarColorPicker.vue';
import TimerEditor from './TimerEditor.vue';
import Unfold from './Unfold.vue';

// Only for setting profiles up, as the Observatory HUD's channels (PLAN Phase 5): each profile is a
// frame with a port in its star color, opening in place onto its Timer, Apps, Sites, Redirect,
// Plan and Profile panels. New profiles, Manage and Reset are under the list, then No session, for
// how sites look between sessions. Everything the extension's settings have is here too. Sessions
// start from the Sky (SkyPage.vue), which keeps this page's purpose clear.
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

// Which profile is open, one at a time, and on which panel.
type Panel = 'timer' | 'apps' | 'sites' | 'redirect' | 'plan' | 'profile';
const panels: { id: Panel; label: string }[] = [
  { id: 'timer', label: 'Timer' },
  { id: 'apps', label: 'Apps' },
  { id: 'sites', label: 'Sites' },
  { id: 'redirect', label: 'Redirect' },
  { id: 'plan', label: 'Plan' },
  { id: 'profile', label: 'Profile' },
];
const open = ref<{ profileId: string; panel: Panel }>();
const toggle = (profileId: string) => {
  confirming.value = undefined;
  open.value = open.value?.profileId === profileId ? undefined : { profileId, panel: 'timer' };
};

const running = computed(() => props.session?.profileId);
// During a Hard session, hidden parts can't be shown again.
const hard = computed(() => !!props.session && endLock(props.session, Date.now()) === 'hard');

// An open profile's name is a field in its frame: Rename selects it to type over, Enter or
// clicking away saves, and Esc puts it back.
async function selectName(profileId: string) {
  await nextTick();
  document.querySelector<HTMLInputElement>(`#name-${CSS.escape(profileId)}`)?.select();
}
function cancelRename(profile: ProfileSummary, event: KeyboardEvent) {
  const input = event.target as HTMLInputElement;
  input.value = profile.name;
  input.blur();
}

// Opens a new profile on its Profile panel with its name ready to type over.
async function openProfile(profileId: string) {
  open.value = { profileId, panel: 'profile' };
  await selectName(profileId);
}
const create = () =>
  emit('run', async () =>
    // Only their colors matter for picking a new one.
    openProfile(await addProfile('New profile', newStarColor(props.profiles.map(colorOnly)))),
  );
const colorOnly = (p: ProfileSummary) => ({ id: p.id, name: p.name, sites: [], starColor: p.starColor ?? undefined });
const duplicate = (profileId: string) => emit('run', async () => openProfile(await duplicateProfile(profileId)));
function rename(profile: ProfileSummary, event: Event) {
  const input = event.target as HTMLInputElement;
  emit('run', async () => {
    await renameProfile(profile.id, input.value);
    // A blank name is ignored, so the saved one goes back in the field.
    if (!input.value.trim()) input.value = profile.name;
  });
}

// Deleting one profile, Manage for several, and Reset all ask once more first, spelled out.
const confirming = ref<'delete' | 'manage' | 'reset'>();
function remove(profileId: string) {
  confirming.value = undefined;
  open.value = undefined;
  emit('run', () => deleteProfiles([profileId]));
}
const canDelete = (profileId: string) => profileId !== running.value && props.profiles.length > 1;

const managing = ref(false);
const picked = ref<string[]>([]);
const keepsOne = computed(() => picked.value.length < props.profiles.length);
function startManaging() {
  managing.value = true;
  picked.value = [];
  open.value = undefined;
  confirming.value = undefined;
}
function deletePicked() {
  const ids = picked.value;
  picked.value = [];
  confirming.value = undefined;
  emit('run', () => deleteProfiles(ids));
}
function reset() {
  confirming.value = undefined;
  emit('run', resetStarterProfiles);
}

const noSessionOpen = ref(false);

const strictness: Record<Strictness, string> = { gentle: 'Gentle', medium: 'Medium', hard: 'Hard' };

function summary(profile: ProfileSummary): string {
  const { minutes } = profile.timer;
  const apps = profile.apps.length;
  const others = otherSitesLevel(profile);
  const sites = profile.sites.filter((site) => site.level !== others).length;
  return [
    minutes > 0 ? `${minutes} min · ${strictness[profile.timer.strictness]}` : 'No timer',
    apps > 0 && `${apps} ${apps === 1 ? 'app' : 'apps'}`,
    sites > 0 && `${sites} ${sites === 1 ? 'site' : 'sites'}`,
    others !== 'allowed' && `every other site ${others}`,
  ]
    .filter((part) => typeof part === 'string')
    .join(' · ');
}
</script>

<template>
  <section class="profiles" aria-labelledby="profiles-intro">
    <p id="profiles-intro" class="intro mono">How each session works · Sessions start from the Sky</p>
    <div class="channels" data-tour="profiles">
      <div
        v-for="profile in profiles"
        :key="profile.id"
        class="card channel"
        :style="{ '--c': starColorFor(profile.id, profile.starColor) }"
      >
        <span class="port" aria-hidden="true" />
        <label v-if="managing" class="pick">
          <input
            v-model="picked"
            type="checkbox"
            :value="profile.id"
            :disabled="profile.id === running"
            :aria-label="`Select ${profile.name}`"
          />
          <b>{{ profile.name }}</b>
          <span class="mono">{{ profile.id === running ? 'Running now' : summary(profile) }}</span>
        </label>
        <button
          v-else
          class="head"
          type="button"
          :aria-expanded="open?.profileId === profile.id"
          :aria-controls="`profile-${profile.id}`"
          @click="toggle(profile.id)"
        >
          <b :class="{ renaming: open?.profileId === profile.id }">{{ profile.name }}</b>
          <span class="stars mono">
            <b>{{ String(starCounts[profile.id] ?? 0).padStart(2, '0') }}</b>
            {{ starCounts[profile.id] === 1 ? 'star' : 'stars' }}
          </span>
          <span class="mono">{{ summary(profile) }}</span>
        </button>
        <!-- An open profile's name is a field, in its place over the head (a field can't go inside
             the button), with Rename beside it. -->
        <span v-if="!managing && open?.profileId === profile.id" class="rename">
          <input
            :id="`name-${profile.id}`"
            :key="profile.name"
            :value="profile.name"
            :maxlength="maxProfileNameLength"
            aria-label="Profile name"
            @change="rename(profile, $event)"
            @keydown.enter="($event.target as HTMLInputElement).blur()"
            @keydown.esc="cancelRename(profile, $event)"
          />
          <button class="key" type="button" @click="selectName(profile.id)">Rename</button>
        </span>
        <Unfold>
          <div v-if="open?.profileId === profile.id" :id="`profile-${profile.id}`">
            <nav class="panels" :aria-label="`Settings for ${profile.name}`">
              <button
                v-for="panel in panels"
                :key="panel.id"
                class="tab mono"
                type="button"
                :aria-current="open.panel === panel.id ? 'page' : undefined"
                @click="open.panel = panel.id"
              >
                {{ panel.label }}
              </button>
            </nav>
            <div :key="open.panel" class="panel">
              <TimerEditor
                v-if="open.panel === 'timer'"
                :timer="profile.timer"
                :ask-goal="profile.askGoal"
                @update:timer="emit('set-timer', profile.id, $event)"
                @update:ask-goal="emit('set-ask-goal', profile.id, $event)"
              />
              <AppRulesEditor
                v-else-if="open.panel === 'apps'"
                :apps="profile.apps"
                :can-hide="canHideApps"
                @update:apps="emit('set-apps', profile.id, $event)"
              />
              <SitesEditor
                v-else-if="open.panel === 'sites'"
                :sites="profile.sites"
                :other-sites="otherSitesLevel(profile)"
                :profile-name="profile.name"
                @update="(sites, others) => emit('set-sites', profile.id, sites, others)"
              />
              <RedirectEditor
                v-else-if="open.panel === 'redirect'"
                :redirect="profile.redirect"
                @update="(gate, links) => emit('run', () => setProfileRedirect(profile.id, gate, links))"
              />
              <PlanEditor
                v-else-if="open.panel === 'plan'"
                :plan="profile.plan"
                @update:plan="emit('set-plan', profile.id, $event)"
              />
              <div v-else class="profile">
                <div class="line">
                  <span aria-hidden="true">Star</span>
                  <StarColorPicker
                    :color="starColorFor(profile.id, profile.starColor)"
                    :profile-name="profile.name"
                    @update:color="emit('set-star-color', profile.id, $event)"
                  />
                </div>
                <p class="help">The color of this profile's stars in your sky.</p>
                <div v-if="confirming !== 'delete'" class="actions">
                  <button
                    class="key"
                    type="button"
                    :disabled="profiles[0]?.id === profile.id"
                    @click="emit('run', () => moveProfile(profile.id, -1))"
                  >
                    Move up
                  </button>
                  <button
                    class="key"
                    type="button"
                    :disabled="profiles[profiles.length - 1]?.id === profile.id"
                    @click="emit('run', () => moveProfile(profile.id, 1))"
                  >
                    Move down
                  </button>
                  <button class="key" type="button" @click="duplicate(profile.id)">Duplicate</button>
                  <button
                    class="key danger"
                    type="button"
                    :disabled="!canDelete(profile.id)"
                    @click="confirming = 'delete'"
                  >
                    Delete
                  </button>
                </div>
                <div v-else class="actions confirm" role="alert">
                  <span>Delete {{ profile.name }}? Its stars stay in your sky.</span>
                  <button class="key" type="button" @click="confirming = undefined">Keep it</button>
                  <button class="key danger" type="button" @click="remove(profile.id)">Yes, delete</button>
                </div>
                <p v-if="profile.id === running" class="help">It's running now, so it can't be deleted.</p>
              </div>
            </div>
          </div>
        </Unfold>
      </div>
    </div>

    <div v-if="!managing" class="actions list-actions">
      <button class="key" type="button" @click="create">+ New profile</button>
      <button class="key" type="button" :disabled="profiles.length < 2" @click="startManaging">Manage</button>
      <button v-if="confirming !== 'reset'" class="key" type="button" @click="confirming = 'reset'">
        Reset starter profiles
      </button>
    </div>
    <div v-if="!managing && confirming === 'reset'" class="actions confirm" role="alert">
      <span>Put Writing, Deep Work and Wind Down back the way they shipped? Your own profiles are kept.</span>
      <button class="key" type="button" @click="confirming = undefined">Cancel</button>
      <button class="key danger" type="button" @click="reset">Yes, reset</button>
    </div>
    <template v-if="managing">
      <p class="help">
        Tick the profiles you don't use any more to delete them together. The running profile can't be deleted, and at
        least one profile always stays.
      </p>
      <div v-if="confirming !== 'manage'" class="actions">
        <button class="key" type="button" @click="picked = profiles.filter((p) => p.id !== running).map((p) => p.id)">
          Select all
        </button>
        <button class="key" type="button" :disabled="!picked.length" @click="picked = []">Clear</button>
        <button class="key danger" type="button" :disabled="!picked.length || !keepsOne" @click="confirming = 'manage'">
          Delete {{ picked.length || '' }}
        </button>
        <button class="key" type="button" @click="managing = false">Done</button>
      </div>
      <div v-else class="actions confirm" role="alert">
        <span
          >Delete {{ picked.length }} profile{{ picked.length === 1 ? '' : 's' }}? Their stars stay in your sky.</span
        >
        <button class="key" type="button" @click="confirming = undefined">Cancel</button>
        <button class="key danger" type="button" @click="deletePicked">Yes, delete</button>
      </div>
      <p v-if="!keepsOne" class="help">At least one profile has to stay. Untick one to delete the rest.</p>
    </template>

    <div v-if="!managing" class="card channel no-session">
      <button class="head" type="button" :aria-expanded="noSessionOpen" @click="noSessionOpen = !noSessionOpen">
        <b>No session</b>
        <span class="mono">How sites look between sessions</span>
      </button>
      <Unfold>
        <NoSessionEditor
          v-if="noSessionOpen"
          :settings="siteSettings"
          :profiles="profiles"
          :locked="hard"
          @update="(settings) => emit('run', () => setSiteSettings(settings))"
        />
      </Unfold>
    </div>

    <p class="help foot">Everything here is kept in step with the browser extension, so it can be changed in either.</p>
  </section>
</template>

<style scoped>
.intro {
  margin: 4px 0 14px;
}

.channels {
  display: grid;
  gap: 12px;
}

/* The profile's port: a glowing dot in its star color on the frame's top edge. */
.port {
  position: absolute;
  top: -3px;
  left: 16px;
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: var(--c);
  box-shadow: 0 0 8px var(--c);
}

.head {
  display: grid;
  grid-template-columns: 1fr auto;
  align-items: center;
  gap: 2px 10px;
  width: 100%;
  padding: 12px 12px 10px;
  border-radius: 0;
  background: none;
  text-align: left;
}

.head > b {
  font-size: 13.5px;
  font-weight: 600;
}

/* The name stays in the head for its place, under the field that covers it. */
.head > b.renaming {
  visibility: hidden;
}

/* The open profile's name field, over the head's name, short of the star count. */
.rename {
  position: absolute;
  top: 7px;
  right: 96px;
  left: 8px;
  display: flex;
  align-items: center;
  gap: 8px;
}

.rename input {
  flex: 1;
  min-width: 0;
  padding: 3px 4px;
  border: 0;
  border-bottom: 1px dashed var(--line);
  outline: 0;
  background: none;
  color: var(--starlight);
  font:
    600 13.5px system-ui,
    sans-serif;
  transition: border-color 300ms;
}

.rename input:hover,
.rename input:focus {
  border-bottom-color: var(--tick-bright);
}

.rename .key {
  flex: none;
  padding: 3px 7px;
}

.stars {
  grid-row: span 2;
  text-align: right;
}

.stars b {
  display: block;
  color: var(--c);
  font:
    200 22px/1 system-ui,
    sans-serif;
  letter-spacing: -0.02em;
  text-shadow: 0 0 12px color-mix(in srgb, var(--c) 50%, transparent);
}

.panels {
  display: flex;
  gap: 14px;
  margin: 0 12px;
  padding: 8px 0;
  border-top: 1px solid var(--line);
  border-bottom: 1px solid var(--line);
}

/* Mono tabs with a glowing dot for the open panel, like the pages' tabs. */
.tab {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 0;
  border-radius: 0;
  background: none;
  transition: color 400ms;
}

.tab::before {
  content: '';
  width: 4px;
  height: 4px;
  border-radius: 50%;
  background: currentColor;
  opacity: 0;
  transition: opacity 400ms;
}

.tab:hover,
.tab[aria-current='page'] {
  color: var(--starlight);
}

.tab[aria-current='page']::before {
  opacity: 1;
  box-shadow: 0 0 6px currentColor;
}

.panel {
  padding: 4px 12px 10px;
  animation: rise 500ms var(--ease);
}

@keyframes rise {
  from {
    opacity: 0;
    translate: 0 6px;
  }
}

.help {
  margin: 10px 0 4px;
  color: var(--faint);
  font-size: 11.5px;
}

.profile {
  display: grid;
  gap: 8px;
  padding-top: 10px;
}

.profile .line {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  font-size: 12.5px;
}

.profile .help {
  margin: 0;
}

.actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px;
}

.actions .key {
  padding: 4px 8px;
}

.key:disabled {
  cursor: default;
  opacity: 0.4;
}

.key.danger:not(:disabled) {
  color: var(--glow);
}

.confirm span {
  flex-basis: 100%;
  color: var(--dim);
  font-size: 12px;
}

.list-actions {
  margin-top: 12px;
}

.confirm:not(.profile .confirm) {
  margin-top: 10px;
}

/* Manage: a tick box in place of each profile's head. */
.pick {
  display: grid;
  grid-template-columns: auto 1fr;
  align-items: center;
  gap: 2px 10px;
  padding: 12px;
  cursor: pointer;
}

.pick .mono {
  grid-column: 2;
}

.no-session {
  margin-top: 16px;
  --c: var(--glint);
}

.no-session .head {
  grid-template-columns: 1fr;
}

.foot {
  margin-top: 14px;
}

@media (prefers-reduced-motion: reduce) {
  .panel {
    animation: none;
  }

  .tab,
  .tab::before {
    transition: none;
  }
}
</style>
