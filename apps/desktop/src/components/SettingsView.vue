<script setup lang="ts">
import type { BlockerStatus, KnownBrowser, OwnQuote, SavedBackup, Settings, UpdateStatus } from '@lock-in/core';
import {
  backupDay,
  glowFor,
  hotkeyLabel,
  importSummary,
  maxBackupBytes,
  maxOwnQuotes,
  maxQuoteAuthorLength,
  maxQuoteLength,
  nextGlow,
  unlockedGlows,
} from '@lock-in/core';
import { openUrl } from '@tauri-apps/plugin-opener';
import { computed, onMounted, ref } from 'vue';
import {
  blockerStatus,
  checkForUpdates,
  exportBackup,
  importBackup,
  installBlocker,
  installUpdate,
  mac,
  releasePage,
  removeBlocker,
  showBackup,
  usePairing,
  useSyncStatus,
} from '../app';
import GlowPicker from './GlowPicker.vue';
import HotkeyField from './HotkeyField.vue';
import Icon from './Icon.vue';
import NumberField from './NumberField.vue';
import Sheet from './Sheet.vue';
import SyncSettings from './SyncSettings.vue';
import Tile from './Tile.vue';
import ToggleSwitch from './ToggleSwitch.vue';

// Settings: a grid of tiles, each with what it's set to now, that open a drawer (Sheet.vue) for
// that group of settings. Each drawer starts with a line on what it's for, and every setting in it
// says what it does underneath.
const props = defineProps<{
  settings: Settings;
  passesLeft: number;
  browsers: KnownBrowser[];
  sessionRunning: boolean;
  /** All the time ever focused, which unlocks glow colors. */
  lifetimeFocusMs: number;
  ownQuotes: OwnQuote[];
  updates?: UpdateStatus;
}>();
const emit = defineEmits<{
  'update:settings': [settings: Settings];
  'forget-browser': [path: string];
  'sample-data': [action: 'add' | 'remove'];
  'add-quote': [text: string, author: string];
  'remove-quote': [id: string];
  /** Take the tour for new users again. */
  tour: [];
  /** A backup was brought in, so the log is read again. */
  imported: [];
  close: [];
}>();
// Sample data is for trying the app while developing it, so release builds don't offer it.
const development = import.meta.env.DEV;

type Drawer = 'sessions' | 'satellites' | 'browsers' | 'sky' | 'quotes' | 'sync' | 'backup' | 'updates' | 'sample';
const drawer = ref<Drawer>();
function open(which: Drawer) {
  drawer.value = which;
  // The helper may have been started or stopped outside the app since Settings opened.
  if (which === 'browsers') void checkBlocker();
}

function save(patch: Partial<Settings>) {
  emit('update:settings', { ...props.settings, ...patch });
}

const counted = (count: number, one: string, many = `${one}s`) => `${count} ${count === 1 ? one : many}`;

// What each tile shows it's set to now.
const sessionsNow = computed(
  () =>
    `${counted(props.settings.passesPerWeek, 'pass', 'passes')} a week · ${
      props.settings.idleMinutes > 0 ? `ends after ${props.settings.idleMinutes} min away` : 'ending when away off'
    }`,
);
const satellitesNow = computed(() =>
  props.settings.satelliteHotkey ? `Hotkey ${hotkeyLabel(props.settings.satelliteHotkey, mac)}` : 'Hotkey off',
);
const browsersNow = computed(() => {
  const names = props.browsers.map((browser) => browser.name);
  if (names.length === 0) return 'None linked yet';
  if (names.length === 1) return `${names[0]} linked`;
  if (names.length === 2) return `${names[0]} and ${names[1]} linked`;
  return `${names.length} linked`;
});
const quotesNow = computed(() =>
  props.ownQuotes.length ? `${counted(props.ownQuotes.length, 'quote')} of your own` : 'None yet',
);

// Sync's tile asks the core itself, since its drawer (SyncSettings.vue) is only there while open.
// A computer asking to join waits on an answer here, so that's lit like a new version.
const syncStatus = useSyncStatus();
const pairing = usePairing();
function host(address: string) {
  try {
    return new URL(address).host;
  } catch {
    return address;
  }
}
const syncAsking = computed(() => pairing.value.phase === 'asking');
const syncNow = computed(() => {
  const phase = pairing.value;
  if (phase.phase === 'asking') return `Add ${phase.deviceName}?`;
  if (phase.phase === 'showing') return 'Showing a pairing code';
  if (phase.phase === 'checking' || phase.phase === 'waiting') return 'Joining a group…';
  const status = syncStatus.value;
  if (!status) return undefined;
  if (!status.server) return 'Off';
  return status.problem ? "Couldn't sync last time" : `On · ${host(status.server)}`;
});

// Blocking without the extension needs a small helper, installed only when it's turned on. macOS
// asks for an administrator's password then, in its own dialog.
const blocker = ref<BlockerStatus>();
const blockerBusy = ref(false);
const blockerProblem = ref('');
const checkBlocker = async () => (blocker.value = await blockerStatus());
onMounted(() => void checkBlocker());

async function withBlocker(action: () => Promise<void>) {
  blockerBusy.value = true;
  blockerProblem.value = '';
  try {
    await action();
  } catch (reason) {
    const message = String(reason);
    blockerProblem.value = message.includes('canceled')
      ? 'Nothing changed: the password prompt was canceled.'
      : `That didn't work: ${message}`;
  } finally {
    blockerBusy.value = false;
    await checkBlocker();
  }
}

function setBlocking(on: boolean) {
  if (!on) return save({ blockWithoutExtension: false });
  void withBlocker(async () => {
    const status = blocker.value;
    if (!status?.installed || !status.upToDate || !status.running) await installBlocker();
    save({ blockWithoutExtension: true });
  });
}

// Quotes of the user's own, for the Sky's quote for the day.
const quoteText = ref('');
const quoteAuthor = ref('');
const quotesFull = computed(() => props.ownQuotes.length >= maxOwnQuotes);
function addQuote() {
  emit('add-quote', quoteText.value, quoteAuthor.value);
  quoteText.value = '';
  quoteAuthor.value = '';
}

// Backups of everything, saved to the Downloads folder and brought in from a file picked here.
// What happened stays on one line under the keys until the next try.
const saved = ref<SavedBackup>();
const backupBusy = ref(false);
const backupNote = ref('');
const backupProblem = ref('');
const picker = ref<HTMLInputElement>();

async function withBackup(action: () => Promise<void>) {
  backupBusy.value = true;
  backupNote.value = '';
  backupProblem.value = '';
  try {
    await action();
  } catch (reason) {
    backupProblem.value = `That didn't work: ${String(reason)}`;
  } finally {
    backupBusy.value = false;
  }
}

const saveBackup = () =>
  withBackup(async () => {
    saved.value = await exportBackup(backupDay(new Date()));
  });

function bringIn(event: Event) {
  const input = event.target as HTMLInputElement;
  const file = input.files?.[0];
  // Cleared, so picking the same file again still counts as a change.
  input.value = '';
  if (!file) return;
  void withBackup(async () => {
    if (file.size > maxBackupBytes) throw 'that file is too big to be a Seiza backup';
    backupNote.value = importSummary(await importBackup(await file.text()));
    emit('imported');
  });
}

// New versions (updates.rs): the app checks once a day unless this is off, and Check now asks
// straight away. Installing restarts the app, so it waits until a session ends.
const newVersion = computed(() => props.updates?.available ?? undefined);
const updateBusy = ref(false);
const updateProblem = ref('');
const checkedAt = new Intl.DateTimeFormat(undefined, { weekday: 'short', hour: 'numeric', minute: '2-digit' });
const updatesAbout = computed(() => {
  const current = props.updates?.currentVersion;
  if (!current) return 'Which version of Seiza you have, and getting the next one.';
  if (newVersion.value) return `Seiza ${newVersion.value} is out. You have ${current}.`;
  return props.updates?.checkedAt
    ? `You have Seiza ${current}, the newest version.`
    : `You have Seiza ${current}. It hasn't looked for a newer one yet.`;
});

async function withUpdates(action: () => Promise<unknown>) {
  updateBusy.value = true;
  updateProblem.value = '';
  try {
    await action();
  } catch (reason) {
    updateProblem.value = `That didn't work: ${String(reason)}`;
  } finally {
    updateBusy.value = false;
  }
}

function setChecking(on: boolean) {
  save({ checkForUpdates: on });
  if (on) void withUpdates(checkForUpdates);
}

// The one place the app asks for support: a quiet line at the very bottom (PLAN.md §8).
const supportUrl = 'https://ko-fi.com/sortelone';

// Glow colors come quietly with lifetime focus: only the ones unlocked are shown, with when the
// next one comes, in hours.
const glows = computed(() => unlockedGlows(props.lifetimeFocusMs));
const glow = computed(() => glowFor(props.settings.glow, props.lifetimeFocusMs));
const hoursSoFar = computed(() => Math.floor(props.lifetimeFocusMs / 3_600_000).toLocaleString());
const glowHelp = computed(() => {
  const next = nextGlow(props.lifetimeFocusMs);
  const soFar = `${hoursSoFar.value} ${hoursSoFar.value === '1' ? 'hour' : 'hours'}`;
  return next
    ? `For the frames' corners and the tabs' dot. More colors come with lifetime focus: ${soFar} so far, and the next at ${next.hours.toLocaleString()} hours.`
    : `For the frames' corners and the tabs' dot. Every color is unlocked, with ${soFar} of focus.`;
});
</script>

<template>
  <section class="settings" aria-label="Settings">
    <div class="tiles">
      <Tile icon="pass" label="Sessions" :value="sessionsNow" @click="open('sessions')" />
      <Tile icon="sat" label="Satellites" :value="satellitesNow" @click="open('satellites')" />
      <Tile icon="globe" label="Browsers" :value="browsersNow" data-tour="browsers" @click="open('browsers')" />
      <Tile
        icon="sky"
        label="Sky"
        :value="`Battery saver ${settings.batterySaver ? 'on' : 'off'} · ${glow.name} glow`"
        @click="open('sky')"
      />
      <Tile icon="quote" label="Your quotes" :value="quotesNow" @click="open('quotes')" />
      <Tile icon="sync" label="Sync" :value="syncNow" @click="open('sync')">
        <template v-if="syncAsking"><span class="dot new" aria-hidden="true" />{{ syncNow }}</template>
      </Tile>
      <Tile icon="box" label="Backup" value="Save or load a copy" @click="open('backup')" />
      <Tile icon="update" label="Updates" @click="open('updates')">
        <template v-if="updates?.installing">Installing {{ newVersion }}…</template>
        <template v-else-if="newVersion"
          ><span class="dot new" aria-hidden="true" />Seiza {{ newVersion }} is out</template
        >
        <template v-else-if="updates?.checkedAt">Up to date · {{ updates.currentVersion }}</template>
        <template v-else-if="updates">Seiza {{ updates.currentVersion }}</template>
      </Tile>
      <Tile v-if="development" icon="star" label="Sample data" value="Dev builds only" wide @click="open('sample')" />
    </div>

    <p class="mono section-label">Help</p>
    <div class="tiles">
      <!-- Starts the tour rather than opening a drawer. -->
      <Tile
        icon="help"
        label="Take the tour again"
        value="A quick look around Seiza, a step at a time"
        wide
        :opens="false"
        @click="emit('tour')"
      />
    </div>

    <button class="key done" type="button" @click="emit('close')">Done · Back to the sky</button>
    <p class="colophon mono">Seiza · AGPL-3.0 · Collects nothing</p>
    <p class="support">
      <a :href="supportUrl" @click.prevent="openUrl(supportUrl)">Support Seiza on Ko-fi ↗</a>
    </p>

    <Sheet
      v-if="drawer === 'sessions'"
      title="Sessions"
      about="How every session behaves, whichever profile it uses."
      @close="drawer = undefined"
    >
      <div class="field">
        <div class="line">
          Emergency passes per week
          <NumberField
            label="Emergency passes per week"
            unit="passes"
            :min="0"
            :max="14"
            :model-value="settings.passesPerWeek"
            @update:model-value="save({ passesPerWeek: $event })"
          />
        </div>
        <div class="line sub">
          Left now
          <span class="mono status"
            ><span class="dot pass" aria-hidden="true" /><b>{{ String(passesLeft).padStart(2, '0') }}</b></span
          >
        </div>
        <p class="help">
          For ending a Hard session before its timer is done. Each one comes back 7 days after it's used. During a Hard
          session this can only go down.
        </p>
      </div>
      <div class="field">
        <ToggleSwitch
          label="End a session when you're away"
          :model-value="settings.idleMinutes > 0"
          @update:model-value="save({ idleMinutes: $event ? 15 : 0 })"
        />
        <div v-if="settings.idleMinutes > 0" class="line sub">
          After
          <NumberField
            label="Minutes away before a session ends"
            unit="min away"
            :min="1"
            :max="120"
            :model-value="settings.idleMinutes"
            @update:model-value="save({ idleMinutes: $event })"
          />
        </div>
        <p class="help">
          For if you tend to forget to end sessions. With no keyboard or mouse input for a while, a session ends by
          itself, and the time away isn't counted. A session running on several computers (Sync) only ends once you've
          been away from all of them.
        </p>
      </div>
    </Sheet>

    <Sheet
      v-if="drawer === 'satellites'"
      title="Satellites"
      about="Satellites are thoughts you park for later, so they don't pull you out of what you're doing. They wait in orbit while you focus, then come back later."
      @close="drawer = undefined"
    >
      <div class="field">
        <HotkeyField :hotkey="settings.satelliteHotkey" />
        <p class="help">
          Opens the satellite box from any app, to park a thought without leaving what you're doing. To change it, press
          Change and then the new keys together. It needs {{ mac ? 'Option' : 'Alt' }}, or two of
          {{ mac ? 'Control, Shift and Command' : 'Control, Shift and the Windows key' }}, so it doesn't take a shortcut
          other apps use. The menu bar can always open the box too.
        </p>
      </div>
    </Sheet>

    <Sheet
      v-if="drawer === 'browsers'"
      title="Browsers"
      about="Browsers that have Seiza's extension link to this app by themselves. Sites are tamed, redirected and restricted through it."
      @close="drawer = undefined"
    >
      <div class="field">
        <div class="line">Linked browsers</div>
        <ul v-if="browsers.length" class="list">
          <li v-for="browser in browsers" :key="browser.path">
            <span class="name" :title="browser.path">{{ browser.name }}</span>
            <span class="mono status"><span class="dot" aria-hidden="true" />Linked</span>
            <button
              class="key"
              type="button"
              :disabled="sessionRunning"
              :aria-label="`Forget ${browser.name}`"
              @click="emit('forget-browser', browser.path)"
            >
              Forget
            </button>
          </li>
        </ul>
        <p v-else class="none">None yet. Browsers show up here once the Seiza extension links to this app.</p>
        <p class="help">
          During a session whose profile tames sites, if one of these runs without the extension, Seiza warns you.
          {{
            sessionRunning
              ? 'Browsers can be forgotten once this session ends.'
              : "Forget a browser you've stopped using."
          }}
        </p>
      </div>
      <div class="field">
        <ToggleSwitch
          label="Close browsers without the extension"
          :model-value="settings.closeBrowsers"
          @update:model-value="save({ closeBrowsers: $event })"
        />
        <p class="help">
          In a Medium or Hard session, the browser closes a minute after the warning. During a Hard session this can't
          be turned off.
        </p>
      </div>
      <div v-if="blocker?.supported" class="field">
        <ToggleSwitch
          label="Block restricted sites in every browser and app"
          :disabled="blockerBusy"
          :model-value="settings.blockWithoutExtension"
          @update:model-value="setBlocking"
        />
        <p class="help">
          For when you just want sites shut, with or without the extension. During a session, the profile's Restricted
          sites can't be reached from any browser or app, Safari included. Whole sites only: Tamed and Redirected sites,
          page rules and Seiza's own pages still need the extension. Tabs already open can keep working for a minute.
        </p>
        <p class="help">
          Turning it on installs a small helper, so macOS asks for your password once. It only edits Seiza's own lines
          in the system's list of sites, and if Seiza stops checking in for five minutes, it unblocks everything by
          itself.<template v-if="settings.blockWithoutExtension">
            During a Hard session this can't be turned off.</template
          >
        </p>
        <p v-if="blocker.installed" class="mono status-line">
          <span class="dot" :class="{ off: !blocker.running }" aria-hidden="true" />
          Helper
          {{ blocker.running ? (blocker.upToDate ? 'running' : 'running an older version') : 'installed, not running' }}
        </p>
        <div v-if="blocker.installed" class="keys">
          <button
            v-if="!blocker.upToDate || !blocker.running"
            class="key"
            type="button"
            :disabled="blockerBusy"
            @click="withBlocker(installBlocker)"
          >
            {{ blocker.running ? 'Update the helper' : 'Reinstall the helper' }}
          </button>
          <button class="key" type="button" :disabled="blockerBusy" @click="withBlocker(removeBlocker)">
            Remove the helper
          </button>
        </div>
        <p v-if="blockerBusy" class="help" role="status">Waiting for macOS…</p>
        <p v-if="blockerProblem" class="help problem" role="alert">{{ blockerProblem }}</p>
      </div>
    </Sheet>

    <Sheet v-if="drawer === 'sky'" title="Sky" about="How your night sky looks and runs." @close="drawer = undefined">
      <div class="field">
        <ToggleSwitch
          label="Battery saver"
          :model-value="settings.batterySaver"
          @update:model-value="save({ batterySaver: $event })"
        />
        <p class="help">
          The stars twinkle 30 times a second instead of 60, so they're a little less smooth. Either way, the sky pauses
          while this window isn't the one you're using, and stops when it's closed.
        </p>
      </div>
      <div class="field">
        <div class="line">
          <span
            >Glow color <span class="faint">· {{ glow.name }}</span
            ><span v-if="glow.hours > 0" class="faint mono"> · {{ glow.hours.toLocaleString() }} hours</span></span
          >
          <GlowPicker :glows="glows" :picked="glow.id" @pick="save({ glow: $event })" />
        </div>
        <p class="help">{{ glowHelp }}</p>
      </div>
    </Sheet>

    <Sheet
      v-if="drawer === 'quotes'"
      title="Your quotes"
      about="Lines that get you back to work. They're mixed in with Seiza's own for the Sky's quote of the day, and picked more often."
      @close="drawer = undefined"
    >
      <div class="field">
        <ul v-if="ownQuotes.length" class="list">
          <li v-for="quote in ownQuotes" :key="quote.id">
            <span class="quote"
              >{{ quote.text }}<span v-if="quote.author" class="faint"> · {{ quote.author }}</span></span
            >
            <button
              class="key"
              type="button"
              :aria-label="`Remove the quote “${quote.text}”`"
              @click="emit('remove-quote', quote.id)"
            >
              Remove
            </button>
          </li>
        </ul>
        <p v-else class="none">None yet. Seiza's own quotes take turns until you add some.</p>
      </div>
      <form class="field" @submit.prevent="addQuote">
        <!-- An input can't draw the frame's corner ticks itself, so a label around it does. -->
        <label class="card box">
          <input
            v-model="quoteText"
            :maxlength="maxQuoteLength"
            placeholder="A line that gets you back to work"
            aria-label="Quote"
          />
        </label>
        <span class="row">
          <label class="card box">
            <input
              v-model="quoteAuthor"
              :maxlength="maxQuoteAuthorLength"
              placeholder="Who said it (optional)"
              aria-label="Who said it"
            />
          </label>
          <button class="key" type="submit" :disabled="!quoteText.trim() || quotesFull"><Icon name="plus" />Add</button>
        </span>
        <p v-if="quotesFull" class="help">
          That's the most quotes Seiza keeps ({{ maxOwnQuotes }}). Remove one to add another.
        </p>
      </form>
    </Sheet>

    <Sheet
      v-if="drawer === 'sync'"
      title="Sync"
      about="Keeps your profiles, satellites, sky and week the same on all your computers. Seiza syncs through a small server you run yourself, and everything is encrypted on this computer first, so the server only sees when and how much."
      @close="drawer = undefined"
    >
      <SyncSettings />
    </Sheet>

    <Sheet
      v-if="drawer === 'backup'"
      title="Backup"
      about="Everything in one file: your profiles, settings and quotes, and everything your sky and weekly report are made from. Keep it somewhere only you can open."
      @close="drawer = undefined"
    >
      <div class="field">
        <div class="line">
          Everything in one file
          <button class="key" type="button" :disabled="backupBusy" @click="saveBackup">Save a copy</button>
        </div>
        <p class="help">
          Sessions, goals, trips to sites and satellites are all in it, with what they say, as well as your profiles,
          settings and quotes.
        </p>
        <p v-if="saved" class="status-line">
          <span class="dot" aria-hidden="true" />
          <span class="saved"
            >Saved in {{ saved.folder || 'your home folder' }} as <b>{{ saved.fileName }}</b></span
          >
          <button class="key" type="button" @click="withBackup(showBackup)">
            Show in {{ mac ? 'Finder' : 'its folder' }}
          </button>
        </p>
      </div>
      <div class="field">
        <div class="line">
          Bring in a backup
          <button class="key" type="button" :disabled="backupBusy || sessionRunning" @click="picker?.click()">
            Load from a file…
          </button>
          <input ref="picker" type="file" accept=".json,application/json" hidden @change="bringIn" />
        </div>
        <p class="help">
          Adds what's in the file to what's here, so nothing here is lost. Profiles in it replace the same ones here,
          and its settings replace these, but the satellite hotkey and blocking stay as they're set on this computer.
          {{ sessionRunning ? 'Importing waits until this session ends.' : '' }}
        </p>
        <p v-if="backupNote" class="help note" role="status">{{ backupNote }}</p>
        <p v-if="backupProblem" class="help problem" role="alert">{{ backupProblem }}</p>
      </div>
    </Sheet>

    <Sheet v-if="drawer === 'updates'" title="Updates" :about="updatesAbout" @close="drawer = undefined">
      <div class="field">
        <p v-if="newVersion" class="status-line">
          <span class="dot new" aria-hidden="true" />
          <span class="version"
            >Seiza <b>{{ newVersion }}</b> is out
            <span class="faint mono">· you have {{ updates?.currentVersion }}</span></span
          >
        </p>
        <p v-else class="mono status-line">
          <span class="dot" :class="{ off: !updates?.checkedAt }" aria-hidden="true" />
          Seiza {{ updates?.currentVersion }}
          {{ updates?.checkedAt ? `· up to date as of ${checkedAt.format(updates.checkedAt)}` : '· not checked yet' }}
        </p>
        <div class="keys">
          <button
            v-if="newVersion && updates?.canInstall"
            class="key primary"
            type="button"
            :disabled="updateBusy || sessionRunning || updates.installing"
            @click="withUpdates(installUpdate)"
          >
            Update and restart
          </button>
          <button v-if="newVersion" class="key" type="button" @click="openUrl(releasePage(newVersion))">
            {{ updates?.canInstall ? "What's new ↗" : 'Download ↗' }}
          </button>
          <button
            class="key"
            type="button"
            :disabled="updateBusy || updates?.checking || updates?.installing"
            @click="withUpdates(checkForUpdates)"
          >
            Check now
          </button>
        </div>
        <p v-if="updates?.installing" class="help" role="status">
          Downloading Seiza {{ newVersion }}. It restarts by itself once it's installed.
        </p>
        <p v-else-if="newVersion && sessionRunning" class="help">Updating waits until this session ends.</p>
        <p v-else-if="newVersion && !updates?.canInstall" class="help">
          This copy wasn't installed from a release, so it can't update itself. The new version's page has its
          downloads.
        </p>
        <p v-if="updateProblem" class="help problem" role="alert">{{ updateProblem }}</p>
      </div>
      <div class="field">
        <ToggleSwitch
          label="Check for updates automatically"
          :model-value="settings.checkForUpdates"
          @update:model-value="setChecking"
        />
        <p class="help">
          Once a day, Seiza asks GitHub whether there's a new version. That's one request, carrying nothing about you
          beyond what any web request does. A new version is offered once on the Sky, then waits here.
        </p>
      </div>
    </Sheet>

    <Sheet
      v-if="development && drawer === 'sample'"
      title="Sample data"
      about="Six weeks of made-up sessions, for trying the sky and the weekly report. Only dev builds have this."
      @close="drawer = undefined"
    >
      <div class="field">
        <div class="line">
          Six weeks of made-up sessions
          <span class="keys">
            <button class="key" type="button" @click="emit('sample-data', 'add')">Add</button>
            <button class="key" type="button" @click="emit('sample-data', 'remove')">Remove</button>
          </span>
        </div>
        <p class="help">Sample sessions are marked, so Remove takes them all out and leaves your own.</p>
      </div>
    </Sheet>
  </section>
</template>

<style scoped>
.settings {
  display: flex;
  flex-direction: column;
  padding-bottom: 12px;
}

/* A small glowing dot on a tile that's waiting on you: a new version, or a computer asking to
   join. */
.tiles .dot.new {
  margin: 0 6px 1px 0;
  vertical-align: middle;
}

/* The page's own lines sit straight on the sky, so they carry a dark glow behind them. */
.done {
  align-self: center;
  margin-top: 20px;
}

.colophon,
.support {
  margin: 12px 0 0;
  text-align: center;
  text-shadow: 0 0 8px rgb(8 11 22 / 0.9);
}

/* Quiet, like the colophon above it: no nags anywhere else. */
.support {
  margin: 4px 0 0;
  font-size: 12px;
}

.support a {
  color: var(--dim);
  text-decoration: underline;
  text-decoration-color: var(--act-line);
  text-underline-offset: 3px;
  transition: color 300ms;
}

.support a:hover,
.support a:focus-visible {
  color: var(--act);
}

/* Inside a drawer: each setting is a field, with a hairline between them, and what it does
   underneath. */
.field {
  display: grid;
  gap: 8px;
  padding: 12px 0;
}

.field:not(.field + .field) {
  padding-top: 0;
}

.field + .field {
  border-top: 1px solid var(--line);
}

.line {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  font-size: 13.5px;
}

.line.sub {
  padding-left: 12px;
  color: var(--dim);
  font-size: 13px;
}

.help {
  margin: 0;
  color: var(--dim);
  font-size: 12px;
  line-height: 1.45;
}

.faint {
  color: var(--faint);
}

.none {
  margin: 0;
  font-size: 13px;
}

.status {
  display: inline-flex;
  align-items: center;
  gap: 6px;
}

.dot.pass,
.dot.new {
  --c: var(--glow);
}

.dot.off {
  --c: var(--faint);
}

/* Linked browsers and your quotes: a row each, with its key at the end. */
.list {
  margin: 0;
  padding: 0;
  list-style: none;
}

.list li {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px 0;
  border-bottom: 1px solid var(--line);
  font-size: 13px;
}

.name,
.quote {
  flex: 1;
  min-width: 0;
  overflow-wrap: anywhere;
}

.status-line {
  display: flex;
  align-items: center;
  gap: 6px;
  margin: 0;
}

.version {
  font-size: 13px;
}

.keys {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.problem {
  color: #ffb3a8;
}

.note {
  color: var(--starlight);
}

/* What the last export did. The file's name keeps its own capitals. */
.saved {
  flex: 1;
  min-width: 0;
  font-size: 12px;
  overflow-wrap: anywhere;
}

.row {
  display: flex;
  gap: 8px;
}

/* An input can't draw the frame's corner ticks itself, so a label around it does. */
.box {
  display: flex;
  flex: 1;
  min-width: 0;
}

.box input {
  flex: 1;
  min-width: 0;
  padding: 8px 10px;
  border: 0;
  outline: 0;
  background: none;
  color: var(--starlight);
  font:
    13px system-ui,
    -apple-system,
    sans-serif;
}

.box input::placeholder {
  color: var(--faint);
}
</style>
