<script lang="ts" setup>
import {
  endLock,
  starColorFor,
  findRecipe,
  formatClock,
  siteFor,
  siteRecipes,
  timerStatus,
  type Profile,
  type SiteRecipe,
  sessionProfile,
} from '@lock-in/core';
import { recipes } from '@lock-in/recipes';
import { computed, onUnmounted, ref } from 'vue';
import EndEarly from '@/components/EndEarly.vue';
import SeizaWordmark from '@/components/SeizaWordmark.vue';
import SiteToggles from '@/components/SiteToggles.vue';

const session = useStorageItem(activeSession);
const profileList = useStorageItem(profiles);
const linked = useStorageItem(desktopLinked);
const offeredTour = useStorageItem(tourOffered);

const activeProfile = computed(() => sessionProfile(profileList.value ?? [], session.value));

// activeTab lets the popup read the current tab's URL when the user opens it. Any site on the
// web can be set here: a built-in one, one already added to a profile, or one to add.
const tab = ref<{ id?: number; url: string }>();
void browser.tabs.query({ active: true, currentWindow: true }).then(([current]) => {
  if (current?.url) tab.value = { id: current.id, url: current.url };
});
const siteRecipe = computed<SiteRecipe | undefined>(() => {
  if (!tab.value || !profileList.value) return undefined;
  return findRecipe(siteRecipes(recipes, profileList.value), tab.value.url) ?? siteFor(recipes, tab.value.url);
});
const sitePath = computed(() => (tab.value ? new URL(tab.value.url).pathname : '/'));

// Ticks once a second, only while the popup is open.
const now = ref(Date.now());
const tick = setInterval(() => (now.value = Date.now()), 1000);
onUnmounted(() => clearInterval(tick));

// Sessions run by the desktop app have its quiet timer; the rest just count up.
const elapsed = computed(() => {
  if (!session.value) return '';
  const status = timerStatus(session.value, now.value);
  if (status.state === 'running') return formatClock(status.remainingMs);
  if (status.state === 'none') return formatClock(status.elapsedMs);
  const since = Math.floor(status.sinceMs / 60_000);
  return session.value.timer?.showSinceDone && since >= 1 ? `Done · ${since} min ago` : 'Done';
});

// Sessions from the desktop app can have a strictness, which applies until the timer is done.
const lock = computed(() => (session.value ? endLock(session.value, now.value) : undefined));
const endingEarly = ref(false);
function requestEnd() {
  if (lock.value) endingEarly.value = true;
  else void endSession();
}

function openSettings() {
  void browser.runtime.openOptionsPage();
  window.close();
}

// The tour for new users runs on the settings page, which it opens. The popup offers it once.
async function takeTour() {
  await tourOffered.setValue(true);
  await browser.tabs.create({ url: `${browser.runtime.getURL('/options.html')}#tour` });
  window.close();
}

// Each profile's star color, as in the app's sky.
const color = (profile: Profile | undefined) => (profile ? starColorFor(profile.id, profile.starColor) : undefined);

function start(profile: Profile) {
  now.value = Date.now();
  void startSession(profile.id);
}
</script>

<template>
  <main>
    <header>
      <h1><SeizaWordmark /></h1>
      <span v-if="linked" class="linked mono" title="Sessions stay in step with the Seiza app">
        <span class="dot" aria-hidden="true" />App linked
      </span>
      <button class="key settings" type="button" @click="openSettings">Settings</button>
    </header>

    <section v-if="session" class="card active" :style="{ '--c': color(activeProfile) }">
      <p class="mono label">In a session</p>
      <h2 class="name"><span class="dot" aria-hidden="true" />{{ activeProfile?.name ?? 'Unknown profile' }}</h2>
      <p class="elapsed" :class="{ done: elapsed.startsWith('Done') }">{{ elapsed }}</p>
      <EndEarly v-if="endingEarly && lock" :lock="lock" @end="endSession()" @cancel="endingEarly = false" />
      <button v-else class="key end" type="button" @click="requestEnd">End session</button>
    </section>

    <!-- Only once storage says there's no session, so a running one doesn't flash this first. -->
    <template v-else-if="session === null && profileList">
      <div v-if="offeredTour === false" class="card offer">
        <p>New here? A quick tour of what Seiza does.</p>
        <span class="offer-buttons">
          <button class="key lit" type="button" @click="takeTour">Take the tour</button>
          <button class="key" type="button" @click="tourOffered.setValue(true)">No thanks</button>
        </span>
      </div>
      <section>
        <p class="mono label">▶ Start a session</p>
        <ul>
          <li v-for="profile in profileList" :key="profile.id">
            <button
              class="card profile"
              type="button"
              :style="{ '--c': color(profile) }"
              :title="`Start a ${profile.name} session`"
              @click="start(profile)"
            >
              <span class="name"><span class="dot" aria-hidden="true" />{{ profile.name }}</span>
              <span class="summary">{{ profileSummary(profile) }}</span>
              <span class="start mono" aria-hidden="true">▶ Start</span>
            </button>
          </li>
        </ul>
      </section>
    </template>

    <SiteToggles
      v-if="siteRecipe && profileList && session !== undefined"
      :recipe="siteRecipe"
      :path="sitePath"
      :tab-id="tab?.id"
      :profiles="profileList"
      :session="session"
    />
  </main>
</template>

<style>
body {
  /* Browsers allow up to 800px. A little over the usual 300px leaves room for the level switch. */
  width: 360px;
  min-height: 0;
}
</style>

<style scoped>
main {
  padding: 14px 14px 16px;
}

header {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-bottom: 14px;
  padding-bottom: 10px;
  border-bottom: 1px solid var(--line);
}

h1 {
  margin: 0;
  font-size: 22px;
}

.linked {
  display: flex;
  align-items: center;
  gap: 5px;
  margin-left: auto;
}

.linked + .settings {
  margin-left: 0;
}

.settings {
  margin-left: auto;
}

/*
 * Settings opens the settings page, so it has the caret that marks what opens something (as
 * theme.css's .caret). It's drawn by CSS so the button's text stays just "Settings", and the
 * second content value keeps screen readers from reading it out.
 */
.settings::after {
  content: '›';
  content: '›' / '';
  color: var(--act);
  font-weight: 300;
  transition: translate 350ms var(--ease);
}

.settings:hover::after {
  translate: 2px 0;
}

.label {
  display: flex;
  align-items: center;
  gap: 6px;
  margin: 0 2px 8px;
}

ul {
  display: grid;
  gap: 8px;
  margin: 0;
  padding: 0;
  list-style: none;
}

/*
 * A profile to start: lit corners to aim at, its star, what it does, and a spelled-out Start in
 * the clickable blue. The star brightens as the corners close in.
 */
.profile {
  display: grid;
  gap: 3px;
  width: 100%;
  padding: 11px 12px 8px;
}

.profile:active {
  scale: 0.98;
}

.name {
  display: flex;
  align-items: center;
  gap: 7px;
  font-size: 13px;
  font-weight: 600;
}

.name .dot {
  transition: box-shadow 350ms;
}

.profile:hover .name .dot,
.profile:focus-visible .name .dot {
  box-shadow:
    0 0 4px 1px var(--c),
    0 0 12px 3px color-mix(in srgb, var(--c) 45%, transparent);
}

.summary {
  color: var(--faint);
  font-size: 11.5px;
  line-height: 1.4;
}

.start {
  margin-top: 5px;
  padding-top: 6px;
  border-top: 1px solid var(--line);
  color: var(--act);
  font:
    12.5px/1.3 system-ui,
    -apple-system,
    sans-serif;
  letter-spacing: 0;
  text-transform: none;
  transition: color 300ms;
}

.profile:hover .start,
.profile:focus-visible .start {
  color: #dbe5ff;
}

/*
 * The running session, like the app's: its profile by its glowing star, then a big clock. A
 * sheen across the top and a little of the profile's color pooling at the bottom, drawn with
 * gradients.
 */
.active {
  padding: 14px 14px 14px;
  text-align: center;
}

.active::before {
  box-shadow:
    inset 0 1px 0 rgb(220 228 255 / 0.14),
    inset 0 -1px 0 rgb(220 228 255 / 0.04),
    inset 0 0 28px rgb(220 228 255 / 0.04);
}

.active::after {
  content: '';
  position: absolute;
  inset: 0;
  z-index: -1;
  border-radius: inherit;
  pointer-events: none;
  background:
    linear-gradient(180deg, rgb(220 228 255 / 0.08), transparent 40%),
    linear-gradient(115deg, transparent 32%, rgb(220 228 255 / 0.045) 44%, transparent 56%),
    radial-gradient(120% 70% at 50% 125%, color-mix(in srgb, var(--c, var(--glint)) 12%, transparent), transparent 70%);
}

.active .label {
  justify-content: center;
  margin: 0;
}

/* The profile's name in the logbook's italic, by its star, which breathes while it runs. */
.name {
  display: flex;
  justify-content: center;
  align-items: center;
  gap: 9px;
  margin: 2px 0 0;
  font: italic 400 19px/1.3 var(--serif);
}

.name .dot {
  box-shadow:
    0 0 4px 1px var(--c),
    0 0 12px 3px color-mix(in srgb, var(--c) 45%, transparent);
  animation: breathe 4s ease-in-out infinite;
}

@keyframes breathe {
  50% {
    opacity: 0.4;
  }
}

.elapsed {
  margin: 4px 0 12px;
  font-size: 46px;
  font-weight: 200;
  letter-spacing: -0.02em;
  line-height: 1.05;
  font-variant-numeric: tabular-nums;
  text-shadow: 0 0 18px color-mix(in srgb, var(--c, var(--glint)) 30%, transparent);
}

.elapsed.done {
  font-size: 28px;
}

.end {
  width: 100%;
  padding: 7px 11px;
  line-height: 1.4;
}

.offer {
  margin-bottom: 14px;
  padding: 10px 12px;
}

.offer p {
  margin: 0;
  color: var(--dim);
  font-size: 12px;
}

.offer-buttons {
  display: flex;
  gap: 6px;
  margin-top: 8px;
}

@media (prefers-reduced-motion: reduce) {
  .settings::after,
  .name .dot,
  .start {
    transition: none;
  }

  .name .dot {
    animation: none;
  }
}
</style>
