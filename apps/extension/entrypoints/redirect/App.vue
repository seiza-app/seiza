<script lang="ts" setup>
import {
  attemptsToday,
  findRecipe,
  parseHttpUrl,
  redirectSettingsFor,
  sessionProfile,
  siteAccess,
  siteFor,
  siteRecipes,
  waitSecondsFor,
  type PageWait,
  type RedirectSettings,
  type SiteRecipe,
  type WhyReason,
} from '@lock-in/core';
import { recipes } from '@lock-in/recipes';
import { computed, onMounted, ref, shallowRef, watch } from 'vue';
import SeizaWordmark from '@/components/SeizaWordmark.vue';
import BlockedCard from './components/BlockedCard.vue';
import WaitCard from './components/WaitCard.vue';
import WhyTap from './components/WhyTap.vue';

// The URL the user was heading to comes after the #. "?expired" means the tab was sent
// back here because its pass ran out, rather than the user trying to visit again.
// Which site it is comes from the profiles too, for sites people added themselves, or else from
// its address, for one the profile keeps away without listing it (its "Every other site").
const target = parseHttpUrl(location.hash.slice(1));
const recipe = shallowRef<SiteRecipe>();
const looked = ref(false);
const expired = new URLSearchParams(location.search).has('expired');

const ready = ref(false);
const profileName = ref('');
const settings = ref<RedirectSettings>();
// Redirected sites get the one page with its wait; restricted ones a plain "off for now".
const blocked = ref(false);
const wait = ref<PageWait>();
const attempts = ref(0);
const visitId = ref('');
const why = ref<WhyReason>();
// Set when the browser keeps sending the site back here, so the page stops instead of looping.
const stuck = ref(false);

const siteName = computed(() => recipe.value?.name ?? '');
const destinationText = computed(() => (target ? `${target.hostname.replace(/^www\./, '')}${target.pathname}` : ''));
const badge = computed(() => {
  if (expired) return `Your pass for ${siteName.value} ran out`;
  return attempts.value <= 1
    ? `First try at ${siteName.value} today`
    : `${ordinal(attempts.value)} try at ${siteName.value} today`;
});

onMounted(async () => {
  if (!target) return;

  const [session, profileList] = await Promise.all([activeSession.getValue(), profiles.getValue()]);
  const site = findRecipe(siteRecipes(recipes, profileList), target) ?? siteFor(recipes, target.href);
  recipe.value = site;
  looked.value = true;
  if (!site) return;
  const profile = sessionProfile(profileList, session);
  const access = siteAccess({
    session,
    profiles: profileList,
    recipeId: site.id,
    path: target.pathname,
    now: Date.now(),
  });

  if (!profile || access === 'open') {
    // The session ended or a pass started since this tab was sent here. Make sure the
    // redirect rules have caught up, then carry on to the site.
    await syncRedirectsNow();
    openTarget();
    return;
  }

  profileName.value = profile.name;
  settings.value = redirectSettingsFor(profile);

  if (access === 'restricted') {
    blocked.value = true;
    visitId.value = await recordGateVisit(site.id, 'blocked');
  } else if (!expired) {
    visitId.value = await recordGateVisit(site.id, 'page');
  }
  attempts.value = attemptsToday(await gateVisits.getValue(), site.id, Date.now());

  if (!blocked.value && session) {
    // A tab sent back after its pass counts as the next attempt for the wait.
    const seconds = waitSecondsFor(settings.value.gate, expired ? attempts.value + 1 : attempts.value);
    wait.value = await pageWaitForTrip(site.id, session.id, seconds);
  }
  ready.value = true;
});

watch(why, (value) => {
  if (visitId.value) void setVisitWhy(visitId.value, value);
});

async function proceed(intention: string) {
  const site = recipe.value;
  if (!target || !site) return;
  const id = visitId.value || (await recordGateVisit(site.id, 'page'));
  await continueToSite(id, site.id, intention);
  openTarget();
}

// Remembered for this tab while it's open, so a redirect rule that's out of date can't loop.
const lastOpenKey = 'seiza:last-open';
const loopWindowMs = 3000;

/**
 * Carries on to the site, unless this tab was sent to the same address a moment ago and came
 * straight back. Then the page says it couldn't open it, rather than trying again and again.
 */
function openTarget() {
  if (!target) return;
  const now = Date.now();
  try {
    const last = JSON.parse(sessionStorage.getItem(lastOpenKey) ?? 'null') as { href?: string; at?: number } | null;
    if (last?.href === target.href && typeof last.at === 'number' && now - last.at < loopWindowMs) {
      sessionStorage.removeItem(lastOpenKey);
      stuck.value = true;
      return;
    }
    sessionStorage.setItem(lastOpenKey, JSON.stringify({ href: target.href, at: now }));
  } catch {
    // Without session storage there's no guard, but the site still opens.
  }
  location.replace(target.href);
}

function tryAgain() {
  stuck.value = false;
  openTarget();
}

function openSettings() {
  void browser.runtime.openOptionsPage();
}

async function backToFocus() {
  if (history.length > 1) {
    history.back();
    return;
  }
  const tab = await browser.tabs.getCurrent();
  if (tab?.id !== undefined) await browser.tabs.remove(tab.id);
}

function ordinal(n: number): string {
  const suffix = n % 100 >= 11 && n % 100 <= 13 ? 'th' : ({ 1: 'st', 2: 'nd', 3: 'rd' }[n % 10] ?? 'th');
  return `${n}${suffix}`;
}
</script>

<template>
  <main>
    <p class="brand">
      <SeizaWordmark /><span v-if="profileName" class="mono"
        >· <b>{{ profileName }}</b></span
      >
    </p>

    <div v-if="stuck" class="card stage">
      <h1 class="stuck">Couldn't open {{ siteName || 'this page' }}</h1>
      <p class="body">The browser kept sending it back here. Give it a moment, then try again.</p>
      <div class="actions">
        <button type="button" class="key primary" @click="backToFocus">Back to focus</button>
        <button type="button" class="key secondary" @click="tryAgain">Try again</button>
      </div>
    </div>

    <template v-else-if="ready && settings">
      <p class="badge"><span class="dot" aria-hidden="true" />{{ badge }}</p>

      <div class="card stage">
        <BlockedCard v-if="blocked" :site-name="siteName" :profile-name="profileName" @back="backToFocus" />
        <WaitCard
          v-else-if="wait"
          :site-name="siteName"
          :wait="wait"
          :require-reason="settings.gate.requireReason"
          :pass-minutes="settings.gate.passMinutes"
          :plan="settings.plan"
          :links="settings.links"
          :stuck="why === 'stuck'"
          @back="backToFocus"
          @continue="proceed"
          @add-plan="openSettings"
        >
          <p class="destination" :title="target?.href">{{ destinationText }}</p>
        </WaitCard>
      </div>

      <footer>
        <WhyTap v-if="visitId" v-model="why" />
      </footer>
    </template>

    <div v-else-if="!target || (looked && !recipe)" class="card stage">
      <h1>Nothing to open here</h1>
      <button type="button" class="key primary" @click="backToFocus">Back to focus</button>
    </div>
  </main>
</template>

<style scoped>
main {
  box-sizing: border-box;
  display: flex;
  flex-direction: column;
  justify-content: center;
  max-width: 480px;
  min-height: 100vh;
  margin: 0 auto;
  padding: 32px 16px;
}

.brand {
  display: flex;
  align-items: baseline;
  gap: 10px;
  margin: 0 0 36px;
  font-size: 24px;
}

.brand .mono {
  font-size: 11px;
  letter-spacing: 0.22em;
}

/* How many tries today, as a small readout by a glowing star. */
.badge {
  display: flex;
  align-items: center;
  gap: 7px;
  align-self: flex-start;
  margin: 0 0 12px;
  padding: 4px 10px;
  border: 1px solid var(--line);
  border-radius: 3px;
  background: var(--sky-raised);
  color: var(--dim);
  font: 11px/1.5 var(--mono);
  letter-spacing: 0.04em;
}

.badge .dot {
  --c: var(--glow);
}

/*
 * The page's one frame, a quiet panel to read: the wait, or "off for now" for restricted sites.
 * A little darker than the sky, with a sheen across the top and a lit top edge, like the app's
 * reading frames.
 */
.stage {
  padding: 24px 22px 22px;
}

.stage::before {
  background-color: rgb(8 11 22 / 0.8);
  box-shadow:
    inset 0 1px 0 rgb(220 228 255 / 0.12),
    inset 0 0 32px rgb(220 228 255 / 0.03),
    0 12px 32px rgb(0 0 0 / 0.3);
}

.stage::after {
  content: '';
  position: absolute;
  inset: 0;
  z-index: -1;
  border-radius: inherit;
  pointer-events: none;
  background:
    linear-gradient(180deg, rgb(220 228 255 / 0.06), transparent 160px),
    linear-gradient(115deg, transparent 30%, rgb(220 228 255 / 0.025) 42%, transparent 54%);
}

.destination {
  overflow: hidden;
  margin: 4px 0 0;
  color: var(--faint);
  font-size: 12px;
  text-overflow: ellipsis;
  white-space: nowrap;
}

/* The page's heading, in the logbook's italic. */
h1 {
  margin: 0 0 24px;
  font: italic 400 29px/1.2 var(--serif);
  letter-spacing: 0.005em;
}

h1.stuck {
  margin: 0;
}

.body {
  margin: 8px 0 24px;
  color: var(--dim);
  font-size: 15px;
}

.actions {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 8px;
}

footer {
  margin-top: 40px;
  padding-top: 20px;
  border-top: 1px solid var(--line);
}
</style>
