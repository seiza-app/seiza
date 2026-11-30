<script setup lang="ts">
import {
  addWeeks,
  formatDuration,
  formatHour,
  formatHourRange,
  maxConstellationNameLength,
  maxPlanLength,
  siteName as nameOfSite,
  starColorFor,
  weeklyReport,
  weekStart,
  type Comet,
  type ProfileSummary,
  type RareEvent,
  type SiteDistractions,
  type Streaks,
  type WeeklyReport,
} from '@lock-in/core';
import { recipes } from '@lock-in/recipes';
import { computed, nextTick, ref, watch } from 'vue';
import { activity } from '../app';
import Icon from './Icon.vue';
import Sheet from './Sheet.vue';
import Unfold from './Unfold.vue';
import WeekPicker from './WeekPicker.vue';

// The weekly report: focus, distractions and satellites for one calendar week, worked out on
// this device from what the app logged, as one scrolling page of quiet reading panels. It opens
// on this week; the keys either side go back to earlier ones, as far as the log goes. Weeks start
// on the first day of the week set on the computer. The week's constellation shows softly behind
// the header (drawn by the sky), named beneath it. The finer detail of the week's trips, and the
// if-then plan drafted from them, open in drawers. Anything rare that happened in the sky that
// week is noted near the end. Streaks are only ever counted up: the one running now, while it is,
// and the longest by the week's end.

const props = defineProps<{
  /** The first day of the week, 0 being Sunday. */
  firstDay: number;
  /** The constellation of the week being shown, if it has one. */
  constellation?: { id: string; name: string; named: boolean };
  /** Every rare event and comet, oldest first. */
  events: RareEvent[];
  comets: Comet[];
  /** Days in a row with a star by the end of the week being shown, `current` only for this week. */
  streaks: Streaks;
  profiles: ProfileSummary[];
  /** Each profile's saved star color, deleted ones' included (`savedStarColors`). */
  starColors: ReadonlyMap<string, string | null>;
}>();
const emit = defineEmits<{
  /** The start of the week being shown, whenever it changes. */
  week: [start: number];
  rename: [id: string, name: string];
  'set-plan': [profileId: string, plan: string];
}>();

const thisWeek = computed(() => weekStart(Date.now(), props.firstDay));
const start = ref(thisWeek.value);
const report = ref<WeeklyReport>();
const firstLoggedAt = ref<number | null>(null);
const error = ref('');
// Whether the calendar for jumping to a week is open.
const picking = ref(false);
// The drawer open over the page, if any.
const sheet = ref<'trips' | 'plan'>();
const slide = ref<'week-forward' | 'week-back'>('week-forward');
watch(start, (to, from) => (slide.value = to > from ? 'week-forward' : 'week-back'));

const siteName = (recipeId: string) => nameOfSite(recipes, recipeId);

watch(start, (week) => emit('week', week), { immediate: true });

watch(
  start,
  async (week) => {
    error.value = '';
    try {
      // The week before too, for the trends.
      const logged = await activity(addWeeks(week, -1), addWeeks(week, 1));
      // Skip it if the arrows moved on while it loaded.
      if (week !== start.value) return;
      firstLoggedAt.value = logged.firstLoggedAt;
      report.value = weeklyReport(logged, week, siteName);
    } catch (reason) {
      error.value = `Couldn't load the week: ${String(reason)}`;
    }
  },
  { immediate: true },
);

// Renaming the week's constellation, in place.
const renaming = ref(false);
const draft = ref('');
const nameInput = ref<HTMLInputElement>();
async function startRenaming() {
  draft.value = props.constellation?.named ? props.constellation.name : '';
  renaming.value = true;
  await nextTick();
  nameInput.value?.focus();
}
function saveName() {
  if (!renaming.value) return;
  renaming.value = false;
  const constellation = props.constellation;
  if (constellation && draft.value.trim() !== (constellation.named ? constellation.name : '')) {
    emit('rename', constellation.id, draft.value);
  }
}
watch(start, () => {
  renaming.value = false;
  sheet.value = undefined;
});

// The notes offer the distraction tip as an if-then plan, drafted from it, to change in a drawer
// and save as that profile's plan (PLAN §12). Only while the profile has none, and only in the
// report.
const planDraft = ref('');
const planSaved = ref(false);
const planProfile = computed(() => props.profiles.find((p) => p.id === report.value?.planIdea?.profileId));
watch(
  () => report.value?.planIdea,
  (idea) => {
    planDraft.value = idea?.plan ?? '';
    planSaved.value = false;
  },
);
function savePlan() {
  const profile = planProfile.value;
  if (!profile || !planDraft.value.trim()) return;
  planSaved.value = true;
  emit('set-plan', profile.id, planDraft.value.trim());
}
const planAbout = computed(() => {
  const idea = report.value?.planIdea;
  const from = idea ? `Drafted from this week's trips to ${siteName(idea.recipeId)}. ` : '';
  return `${from}Decide now what you'll do when the urge comes, and the redirect page shows it to you each time you reach for a redirected site.`;
});

const firstWeek = computed(() =>
  firstLoggedAt.value === null ? thisWeek.value : weekStart(firstLoggedAt.value, props.firstDay),
);
// No trends against a week before anything was logged.
const hasLastWeek = computed(() => start.value > firstWeek.value);

const dateFormat = new Intl.DateTimeFormat(undefined, { day: 'numeric', month: 'short' });
const range = computed(() => `${dateFormat.format(start.value)} – ${dateFormat.format(addWeeks(start.value, 1) - 1)}`);
// Under the range on the week key. Rounded, since a week across a clock change is an hour short.
const title = computed(() => {
  const ago = Math.round((thisWeek.value - start.value) / (7 * 24 * 60 * 60 * 1000));
  if (ago <= 0) return 'This week';
  if (ago === 1) return 'Last week';
  return `${ago} weeks ago`;
});

const days = computed(() =>
  Array.from({ length: 7 }, (_, i) => {
    const day = new Date(start.value);
    day.setDate(day.getDate() + i);
    return {
      at: day.getTime(),
      short: day.toLocaleDateString(undefined, { weekday: 'short' }),
      long: day.toLocaleDateString(undefined, { weekday: 'long' }),
    };
  }),
);

const plural = (count: number, word: string) => `${count} ${word}${count === 1 ? '' : 's'}`;

const focus = computed(() => report.value?.focus);

// The focus trace: this week as a line, as far as today, over the week before as a dashed line,
// with the busiest day marked. As wide as the panel's inside, so its labels draw at their size.
const trace = { width: 340, height: 118 };
const focusTrace = computed(() => {
  const week = focus.value;
  if (!week) return undefined;
  const sofar = days.value.filter((day) => day.at <= Date.now()).length;
  const before = hasLastWeek.value ? week.lastWeekDays : undefined;
  const most = Math.max(1, ...week.days, ...(before ?? []));
  const at = (ms: number, i: number) => ({
    x: 12 + (i * (trace.width - 24)) / 6,
    y: trace.height - 20 - (ms / most) * (trace.height - 46),
  });
  const line = (list: number[]) =>
    list
      .map((ms, i) => at(ms, i))
      .map(({ x, y }) => `${x},${y}`)
      .join(' ');
  const shown = week.days.slice(0, Math.max(1, sofar));
  const peakMs = Math.max(0, ...week.days);
  const peakIndex = week.days.indexOf(peakMs);
  return {
    points: shown.map((ms, i) => ({ ...at(ms, i), title: `${days.value[i]!.long}: ${formatDuration(ms)}` })),
    line: line(shown),
    before: before && line(before),
    axis: days.value.map((day, i) => ({ x: at(0, i).x, label: day.short })),
    peak:
      peakMs > 0
        ? {
            ...at(peakMs, peakIndex),
            index: peakIndex,
            label: `Peak · ${days.value[peakIndex]!.short} · ${formatDuration(peakMs)}`,
          }
        : undefined,
  };
});
const traceLabel = computed(
  () =>
    `Focus by day: ${
      focus.value?.days.map((ms, i) => `${days.value[i]!.long} ${formatDuration(ms)}`).join(', ') ?? ''
    }`,
);

// Each profile's share of the week's focus, in its star color.
const colorOf = (id: string) => starColorFor(id, props.starColors.get(id));
// Trends glow green when they went the way you'd hope, and stay dim otherwise, so a slower week
// isn't marked against you.
const focusTrend = computed(() => {
  if (!focus.value || !hasLastWeek.value) return undefined;
  const change = focus.value.focusedMs - focus.value.lastWeekMs;
  if (Math.abs(change) < 60_000) {
    return focus.value.focusedMs ? { text: 'About the same as last week', good: false } : undefined;
  }
  return { text: `${change > 0 ? '↑' : '↓'} ${formatDuration(Math.abs(change))} on last week`, good: change > 0 };
});
const sessionsLine = computed(() => {
  if (!focus.value) return '';
  const parts = [`Longest ${formatDuration(focus.value.longestMs)}`];
  if (focus.value.overtimeMs) parts.push(`${formatDuration(focus.value.overtimeMs)} past the timer`);
  return parts.join(' · ');
});
// Goals set at the start of sessions, and how "Did you do it?" was answered.
const goalsLine = computed(() => {
  const goals = focus.value?.goals;
  if (!goals?.set) return '';
  const unanswered = goals.set - goals.met - goals.missed;
  const done = `${goals.met} of ${plural(goals.set, 'goal')} done`;
  return unanswered ? `${done} · ${unanswered} unanswered` : done;
});
// Only from two days in a row, since one day isn't a streak yet.
const streakLine = computed(() => {
  const { current, longest } = props.streaks;
  if (current >= 2) {
    return current === longest
      ? `On a ${current}-day streak, your longest yet`
      : `On a ${current}-day streak · longest ${longest} days`;
  }
  return longest >= 2 ? `Longest streak: ${longest} days` : '';
});
const endings = computed(() => {
  if (!focus.value) return '';
  const { emergencyPasses, idle, broken } = focus.value;
  return [
    emergencyPasses && `${emergencyPasses} ended early with an emergency pass`,
    idle && `${idle} ended while you were away`,
    broken && `${broken} broken by a browser without the extension`,
  ]
    .filter((part) => typeof part === 'string')
    .join(' · ');
});

const distractions = computed(() => report.value?.distractions);
const visitsTrend = computed(() => {
  if (!distractions.value || !hasLastWeek.value) return undefined;
  const change = distractions.value.visits - distractions.value.lastWeekVisits;
  if (!change) return distractions.value.visits ? { text: 'The same as last week', good: false } : undefined;
  return { text: `${Math.abs(change)} ${change > 0 ? 'more' : 'fewer'} than last week`, good: change < 0 };
});
// Only when one site clearly had more trips than the rest.
const topSite = computed(() => {
  const [first, second] = distractions.value?.sites ?? [];
  return first && (!second || first.visits > second.visits) ? siteName(first.recipeId) : undefined;
});
const siteLine = (site: SiteDistractions) =>
  [
    plural(site.visits, 'trip'),
    site.why && `mostly when ${site.why}`,
    site.peakHour !== undefined && formatHourRange(site.peakHour),
  ]
    .filter((part) => typeof part === 'string')
    .join(' · ');
const capitalized = (text: string) => `${text[0]!.toUpperCase()}${text.slice(1)}`;

const satellites = computed(() => report.value?.satellites);
const outcomes = computed(() => {
  if (!satellites.value) return '';
  const { done, tasks, waiting, deleted, snoozes } = satellites.value;
  return [
    done && `${done} done`,
    tasks && `${tasks} on the task list`,
    waiting && `${waiting} still waiting`,
    deleted && `${deleted} deleted`,
    snoozes && `snoozed ${plural(snoozes, 'time')}`,
  ]
    .filter((part) => typeof part === 'string')
    .join(' · ');
});

const weekday = new Intl.DateTimeFormat(undefined, { weekday: 'long' });
const month = new Intl.DateTimeFormat(undefined, { month: 'long' });
const inWeek = (at: number) => at >= start.value && at < addWeeks(start.value, 1);
/** What happened and on which day, e.g. "An aurora, for your longest session yet" on "Friday". */
function eventLine(event: RareEvent) {
  const planet = `${month.format(event.at)}'s planet`;
  const what = {
    shootingStar: 'a shooting star',
    meteorShower: 'a meteor shower',
    aurora: 'an aurora',
    supernova: 'a supernova',
    moonCrash: `a moon crashed into ${planet}`,
    split: `a chunk broke off ${planet}`,
    shatter: `${planet} shattered into a ring of debris`,
  }[event.kind];
  const why =
    event.reason === 'longestSession'
      ? ', for your longest session yet'
      : event.reason === 'longestStreak'
        ? `, for your longest streak yet: ${event.streakDays} days in a row`
        : '';
  return { id: event.id, what: `${capitalized(what)}${why}`, day: weekday.format(event.at) };
}
const skyLines = computed(() => props.events.filter((event) => inWeek(event.at)).map(eventLine));
const weekComets = computed(() => props.comets.filter((comet) => inWeek(comet.at)).length);

const mostTrips = computed(() => Math.max(1, ...(distractions.value?.hours ?? [])));

const empty = computed(() => !focus.value?.sessions && !distractions.value?.visits && !satellites.value?.launched);
</script>

<template>
  <section class="week" aria-labelledby="week-title">
    <nav class="weeks" aria-label="Weeks">
      <button
        type="button"
        class="key step"
        aria-label="Week before"
        :disabled="start <= firstWeek"
        @click="start = addWeeks(start, -1)"
      >
        <Icon name="back" />
      </button>
      <h2 id="week-title" class="heading">
        <button
          type="button"
          class="key which"
          aria-haspopup="dialog"
          :aria-expanded="picking"
          :aria-label="`${range}, ${title}. Pick a week`"
          @click="picking = !picking"
        >
          <b>{{ range }}</b>
          <small>{{ title }}<Icon name="down" class="turn" /></small>
        </button>
      </h2>
      <button
        type="button"
        class="key step"
        aria-label="Week after"
        :disabled="start >= thisWeek"
        @click="start = addWeeks(start, 1)"
      >
        <Icon name="next" />
      </button>
    </nav>
    <Transition name="fade" mode="out-in">
      <div v-if="constellation" :key="constellation.id" class="named">
        <form v-if="renaming" class="rename" @submit.prevent="saveName">
          <!-- A text box can't draw the frame's corner ticks itself, so a label around it does. -->
          <label class="card box">
            <input
              ref="nameInput"
              v-model="draft"
              :maxlength="maxConstellationNameLength"
              :placeholder="constellation.named ? 'A made-up name' : constellation.name"
              aria-label="This week's constellation"
              @keydown.esc.prevent="renaming = false"
              @blur="saveName"
            />
          </label>
        </form>
        <template v-else>
          <span class="name"><span class="sky-mark" aria-hidden="true">✦</span> {{ constellation.name }}</span>
          <button
            type="button"
            class="key rename-key"
            aria-label="Rename this week's constellation"
            @click="startRenaming"
          >
            Rename
          </button>
        </template>
      </div>
    </Transition>
    <Unfold>
      <div v-if="picking" class="picker-space">
        <WeekPicker
          :selected="start"
          :first-day="firstDay"
          :earliest="firstWeek"
          :latest="thisWeek"
          @pick="
            (week: number) => {
              start = week;
              picking = false;
            }
          "
          @close="picking = false"
        />
      </div>
    </Unfold>

    <!-- Weeks slide in from the side of the key that was pressed. Each part sits in its own dark
         panel, so the reading stays clear over the sky. -->
    <Transition :name="slide" mode="out-in">
      <div :key="report?.start ?? 'loading'" class="report">
        <div v-if="error" class="card part">
          <p class="error" role="alert">{{ error }}</p>
        </div>
        <div v-else-if="report && empty" class="card part">
          <p class="empty">
            Nothing logged
            {{ start === thisWeek ? 'yet this week. Start a session and it shows up here.' : 'that week.' }}
          </p>
        </div>

        <template v-else-if="report && focus && distractions && satellites">
          <section class="card part" aria-labelledby="week-focus">
            <header class="head">
              <h3 id="week-focus" class="log-title">Focus</h3>
              <p class="big">
                <b>{{ formatDuration(focus.focusedMs) }}</b>
                <small v-if="focusTrend" :class="{ good: focusTrend.good }">{{ focusTrend.text }}</small>
              </p>
            </header>
            <svg
              v-if="focusTrace"
              class="trace"
              :viewBox="`0 0 ${trace.width} ${trace.height}`"
              role="img"
              :aria-label="traceLabel"
            >
              <polyline v-if="focusTrace.before" class="before" :points="focusTrace.before" />
              <template v-if="focusTrace.peak">
                <line
                  class="peak-line"
                  :x1="focusTrace.peak.x"
                  :x2="focusTrace.peak.x"
                  :y1="focusTrace.peak.y - 6"
                  y2="12"
                />
                <text
                  class="peak"
                  :x="focusTrace.peak.index > 3 ? focusTrace.peak.x - 6 : focusTrace.peak.x + 6"
                  y="14"
                  :text-anchor="focusTrace.peak.index > 3 ? 'end' : 'start'"
                >
                  {{ focusTrace.peak.label.toUpperCase() }}
                </text>
              </template>
              <polyline class="this" :points="focusTrace.line" />
              <circle
                v-for="(point, i) in focusTrace.points"
                :key="i"
                :class="{ top: i === focusTrace.peak?.index }"
                :cx="point.x"
                :cy="point.y"
                :r="i === focusTrace.peak?.index ? 3.5 : 2"
              >
                <title>{{ point.title }}</title>
              </circle>
              <text v-for="day in focusTrace.axis" :key="day.x" class="axis" :x="day.x" :y="trace.height - 2">
                {{ day.label.toUpperCase() }}
              </text>
            </svg>
            <p v-if="focusTrace?.before" class="mono legend">— This week &nbsp; ┄ Week before</p>
            <template v-if="focus.profiles.length">
              <div class="stack" aria-hidden="true">
                <i
                  v-for="profile in focus.profiles"
                  :key="profile.id"
                  :style="{ '--c': colorOf(profile.id), flex: profile.focusedMs || 1 }"
                />
              </div>
              <ul class="rows" aria-label="By profile">
                <li v-for="profile in focus.profiles" :key="profile.id">
                  <span class="who">
                    <span class="dot" :style="{ '--c': colorOf(profile.id) }" aria-hidden="true" />{{ profile.name }}
                  </span>
                  <span class="mono">
                    <b>{{ formatDuration(profile.focusedMs) }}</b> · {{ plural(profile.sessions, 'session') }}
                  </span>
                </li>
              </ul>
            </template>
            <p v-if="streakLine" class="help">{{ streakLine }}.</p>
          </section>

          <section v-if="focus.sessions" class="card part" aria-labelledby="week-sessions">
            <header class="head">
              <h3 id="week-sessions" class="log-title">Sessions</h3>
              <p class="big">
                <b>{{ focus.sessions }}</b>
              </p>
            </header>
            <p class="line-note">{{ sessionsLine }}</p>
            <p v-if="goalsLine" class="line-note">{{ goalsLine }}</p>
            <p v-if="endings" class="line-note">{{ endings }}</p>
          </section>

          <section class="card part" aria-labelledby="week-distractions">
            <header class="head">
              <h3 id="week-distractions" class="log-title">Distractions</h3>
              <p class="big">
                <b>{{ distractions.visits }}</b>
                <small>{{ distractions.visits === 1 ? 'trip' : 'trips' }}</small>
                <small v-if="visitsTrend" :class="{ good: visitsTrend.good }">{{ visitsTrend.text }}</small>
              </p>
            </header>
            <template v-if="distractions.visits">
              <p class="line-note">
                You went back to focus <b>{{ distractions.turnedBack }} of {{ distractions.visits }}</b> times.
                <template v-if="topSite">Most trips were to {{ topSite }}.</template>
              </p>
              <button type="button" class="key more" aria-haspopup="dialog" @click="sheet = 'trips'">
                See trips by time and site <span class="caret" aria-hidden="true">›</span>
              </button>
            </template>
          </section>

          <section class="card part" aria-labelledby="week-satellites">
            <header class="head">
              <h3 id="week-satellites" class="log-title">Satellites</h3>
              <p class="big">
                <b>{{ satellites.launched }}</b>
                <small>launched</small>
              </p>
            </header>
            <p v-if="outcomes" class="line-note">{{ outcomes }}</p>
          </section>

          <section v-if="skyLines.length || weekComets" class="card part" aria-labelledby="week-sky">
            <header class="head">
              <h3 id="week-sky" class="log-title">In the sky</h3>
            </header>
            <ul v-if="skyLines.length" class="rows">
              <li v-for="line in skyLines" :key="line.id">
                <span class="who"><span class="sky-mark" aria-hidden="true">✦</span> {{ line.what }}</span>
                <span class="mono">{{ line.day }}</span>
              </li>
            </ul>
            <p v-if="weekComets" class="line-note">{{ plural(weekComets, 'comet') }} for going back to focus</p>
          </section>

          <section v-if="report.suggestions.length" class="card part" aria-labelledby="week-notes">
            <header class="head">
              <h3 id="week-notes" class="log-title">Notes</h3>
            </header>
            <p v-for="tip in report.suggestions" :key="tip" class="note-text">{{ tip }}</p>
            <button
              v-if="planProfile && !planProfile.plan"
              type="button"
              class="key more"
              aria-haspopup="dialog"
              @click="sheet = 'plan'"
            >
              Write an if-then plan for {{ planProfile.name }} <span class="caret" aria-hidden="true">›</span>
            </button>
            <p v-else-if="planProfile && planSaved" class="help">
              Saved as {{ planProfile.name }}'s plan. Change it any time in Profiles › {{ planProfile.name }} › Plan.
            </p>
          </section>
        </template>
      </div>
    </Transition>

    <Sheet
      v-if="sheet === 'trips' && distractions"
      title="Distractions"
      :owner="{ name: range }"
      about="Trips are times you reached for a redirected site. Going back to focus means you left the redirect page instead of going on to the site."
      @close="sheet = undefined"
    >
      <div class="field">
        <div class="line">
          {{ plural(distractions.visits, 'trip') }}
          <span v-if="visitsTrend" class="trend" :class="{ good: visitsTrend.good }">{{ visitsTrend.text }}</span>
        </div>
        <p class="help">You went back to focus {{ distractions.turnedBack }} of {{ distractions.visits }} times.</p>
      </div>
      <div class="field">
        <div class="line">By time of day</div>
        <ol class="scope" aria-label="Trips by time of day">
          <li
            v-for="(count, hour) in distractions.hours"
            :key="hour"
            :class="{ zero: !count }"
            :style="{ height: `${(count / mostTrips) * 100}%` }"
            :title="`${formatHour(hour)}: ${plural(count, 'trip')}`"
          >
            <span class="hidden">{{ formatHour(hour) }}: {{ plural(count, 'trip') }}</span>
          </li>
        </ol>
        <p class="hours mono" aria-hidden="true">
          <span>12am</span><span>6am</span><span>12pm</span><span>6pm</span><span>12am</span>
        </p>
      </div>
      <div v-if="distractions.sites.length" class="field">
        <div class="line">By site</div>
        <ul class="list">
          <li v-for="site in distractions.sites" :key="site.recipeId">
            <span>{{ siteName(site.recipeId) }}</span>
            <span class="mono">{{ siteLine(site) }}</span>
          </li>
        </ul>
      </div>
      <div v-if="distractions.whys.length" class="field">
        <div class="line">Why</div>
        <ul class="list">
          <li v-for="why in distractions.whys" :key="why.why">
            <span>{{ capitalized(why.why) }}</span>
            <span class="mono">{{ plural(why.visits, 'trip') }}</span>
          </li>
        </ul>
        <p class="help">Your answers to "What brought you here?" on the redirect page.</p>
      </div>
      <div v-if="distractions.intentions.length" class="field">
        <div class="line">What you came for</div>
        <ul class="list">
          <li v-for="intention in distractions.intentions" :key="intention.text">
            <span class="intention">{{ intention.text }}</span>
            <span v-if="intention.count > 1" class="mono">×{{ intention.count }}</span>
          </li>
        </ul>
        <p class="help">From the redirect page, when Ask for a reason to go on is on.</p>
      </div>
    </Sheet>

    <Sheet
      v-if="sheet === 'plan' && planProfile"
      title="If-then plan"
      :owner="{ name: range }"
      :about="planAbout"
      @close="sheet = undefined"
    >
      <p v-if="planSaved" class="help saved">
        Saved as {{ planProfile.name }}'s plan. Change it any time in Profiles › {{ planProfile.name }} › Plan.
      </p>
      <form v-else class="field plan" @submit.prevent="savePlan">
        <div class="line">A plan for {{ planProfile.name }}</div>
        <!-- A text box can't draw the frame's corner ticks itself, so a label around it does. -->
        <label class="card box">
          <textarea
            v-model="planDraft"
            aria-label="If-then plan"
            rows="3"
            :maxlength="maxPlanLength"
            @keydown.enter.exact.prevent="savePlan"
          />
        </label>
        <p class="help">
          Planning "when this happens, I'll do that" ahead of time is one of the best-tested ways to change a habit.
        </p>
        <div>
          <button class="key primary" type="submit" :disabled="!planDraft.trim()">
            Save as {{ planProfile.name }}'s plan
          </button>
        </div>
      </form>
    </Sheet>
  </section>
</template>

<style scoped>
/* Which week: square keys either side of the range, which opens the calendar. */
.weeks {
  display: grid;
  grid-template-columns: auto 1fr auto;
  align-items: center;
  gap: 8px;
}

.step {
  width: 34px;
  height: 34px;
  padding: 0;
}

.heading {
  margin: 0;
  font: inherit;
}

.which {
  display: grid;
  justify-items: center;
  gap: 1px;
  width: 100%;
  padding: 4px 0;
}

.which b {
  color: var(--starlight);
  font-size: 14px;
  font-weight: 600;
}

.which small {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  font-size: 11.5px;
}

.which .turn {
  width: 11px;
  height: 11px;
  transition: rotate 400ms var(--ease);
}

[aria-expanded='true'] .turn {
  rotate: 180deg;
}

/* The week's constellation shows behind the header, named here beneath it. */
.named {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 10px;
  min-height: 30px;
  margin-top: 6px;
  font-size: 13px;
  text-shadow: 0 0 8px rgb(8 11 22 / 0.9);
}

.name {
  color: var(--glint);
  font-weight: 500;
  letter-spacing: 0.02em;
}

.rename-key {
  padding: 3px 9px;
  font-size: 12px;
}

.box {
  display: flex;
}

.rename input {
  width: 220px;
  padding: 5px 10px;
  border: 0;
  outline: none;
  background: none;
  color: var(--starlight);
  font:
    13px system-ui,
    sans-serif;
  text-align: center;
}

.picker-space {
  padding-top: 10px;
}

/* One scrolling page: a quiet panel for each part of the week. */
.report {
  display: grid;
  gap: 10px;
  margin-top: 10px;
}

.part {
  display: grid;
  gap: 8px;
  padding: 12px 14px;
}

p {
  margin: 0;
}

/* A part's logbook heading, with its figure across from it. */
.head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 4px 12px;
}

.head h3 {
  flex: none;
}

.big {
  display: flex;
  align-items: baseline;
  flex-wrap: wrap;
  justify-content: flex-end;
  gap: 2px 8px;
  text-align: right;
}

.big b {
  color: var(--starlight);
  font: 300 24px/1.1 var(--mono);
}

.big small {
  color: var(--dim);
  font: 12px var(--mono);
}

.big small.good,
.trend.good {
  color: #9fe3c9;
}

.line-note,
.help {
  color: var(--dim);
  font-size: 12.5px;
  line-height: 1.45;
}

.help {
  font-size: 12px;
}

.line-note b {
  color: var(--starlight);
  font-weight: 500;
}

.note-text {
  color: #d3d9ec;
  font-size: 13px;
  line-height: 1.45;
}

.note-text + .note-text {
  padding-top: 6px;
  border-top: 1px dashed var(--line);
}

/* The one way deeper from a part: a worded key that opens a drawer. */
.more {
  justify-self: start;
  margin-top: 2px;
}

.trace {
  display: block;
  width: 100%;
  height: auto;
  overflow: visible;
}

.trace polyline {
  fill: none;
}

.trace .this {
  stroke: var(--glow);
  stroke-width: 1.4;
  filter: drop-shadow(0 0 4px rgb(245 200 107 / 0.6));
}

.trace .before {
  stroke: rgb(220 228 255 / 0.3);
  stroke-dasharray: 3 4;
}

.trace circle {
  fill: #0b1020;
  stroke: var(--glow);
}

.trace circle.top {
  fill: var(--glow);
}

.trace .peak-line {
  stroke: rgb(245 200 107 / 0.5);
}

.trace text {
  font: 9px var(--mono);
  letter-spacing: 0.08em;
}

.trace .peak {
  fill: var(--glow);
}

.trace .axis {
  fill: var(--faint);
  text-anchor: middle;
}

.legend {
  margin-top: -4px;
  text-align: center;
}

.stack {
  display: flex;
  gap: 2px;
  height: 6px;
  margin-top: 2px;
}

.stack i {
  border-radius: 2px;
  background: var(--c);
  box-shadow: 0 0 8px -1px var(--c);
}

.rows {
  display: grid;
  gap: 4px;
  margin: 0;
  padding: 0;
  list-style: none;
}

.rows li {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 10px;
  font-size: 13px;
}

.rows .mono {
  flex: none;
}

.who {
  display: inline-flex;
  min-width: 0;
  align-items: baseline;
  gap: 8px;
}

.who .dot {
  align-self: center;
}

/* Inside a drawer: each group with a line heading it, then what's in it. */
.field {
  display: grid;
  gap: 6px;
  padding: 12px 0;
  border-top: 1px solid var(--line);
}

.field:first-child,
.about + .field {
  padding-top: 0;
  border-top: 0;
}

.line {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 10px;
  font-size: 14px;
}

.trend {
  color: var(--dim);
  font: 11px var(--mono);
}

.list {
  display: grid;
  margin: 0;
  padding: 0;
  list-style: none;
}

.list li {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 10px;
  padding: 8px 0;
  border-bottom: 1px solid var(--line);
  font-size: 13.5px;
}

.list .mono {
  flex: none;
  text-align: right;
}

.intention {
  overflow-wrap: anywhere;
}

/* Trips in each hour of the day, as thin bars. */
.scope {
  display: grid;
  grid-template-columns: repeat(24, 1fr);
  align-items: end;
  gap: 3px;
  height: 54px;
  margin: 4px 0 0;
  padding: 0;
  border-bottom: 1px solid var(--line);
  list-style: none;
}

.scope li {
  min-height: 1px;
  border-radius: 1px 1px 0 0;
  background: #f2a7c3;
  box-shadow: 0 0 6px -1px #f2a7c3;
}

.scope li.zero {
  background: rgb(220 228 255 / 0.15);
  box-shadow: none;
}

.hours {
  display: flex;
  justify-content: space-between;
}

.hidden {
  position: absolute;
  width: 1px;
  height: 1px;
  overflow: hidden;
  clip-path: inset(50%);
  white-space: nowrap;
}

.plan textarea {
  flex: 1;
  min-width: 0;
  padding: 8px 10px;
  border: 0;
  outline: 0;
  background: none;
  color: var(--starlight);
  font:
    13px/1.5 system-ui,
    sans-serif;
  resize: none;
}

.plan .key {
  margin-top: 4px;
}

.saved {
  font-size: 12.5px;
}

.empty {
  padding: 8px 0;
  color: var(--dim);
  font-size: 13px;
  text-align: center;
}

.error {
  color: #f0a3a3;
  font-size: 12px;
}

.fade-enter-active,
.fade-leave-active {
  transition: opacity 400ms ease;
}

.fade-enter-from,
.fade-leave-to {
  opacity: 0;
}

.week-forward-enter-active,
.week-back-enter-active {
  transition:
    opacity 360ms ease,
    transform 460ms cubic-bezier(0.2, 0.8, 0.2, 1),
    filter 360ms ease;
}

.week-forward-leave-active,
.week-back-leave-active {
  transition:
    opacity 180ms ease,
    transform 200ms ease-in,
    filter 180ms ease;
}

.week-forward-enter-from,
.week-back-leave-to {
  opacity: 0;
  transform: translateX(28px);
  filter: blur(3px);
}

.week-forward-leave-to,
.week-back-enter-from {
  opacity: 0;
  transform: translateX(-28px);
  filter: blur(3px);
}

@media (prefers-reduced-motion: reduce) {
  .week-forward-enter-from,
  .week-forward-leave-to,
  .week-back-enter-from,
  .week-back-leave-to {
    transform: none;
    filter: none;
  }

  .which .turn {
    transition: none;
  }
}
</style>
