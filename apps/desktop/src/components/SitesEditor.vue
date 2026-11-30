<script setup lang="ts">
import type { OtherSitesLevel, Profile, SiteLevel, SiteRecipe, SiteRule } from '@lock-in/core';
import {
  hasRoomForOwnSite,
  maxOwnSites,
  otherSiteLevels,
  ownSiteDomain,
  ownSiteRecipe,
  siteFor,
  siteLevels,
  withSiteLevel,
  withSiteRemoved,
} from '@lock-in/core';
import { recipes } from '@lock-in/recipes';
import { computed, nextTick, onMounted, onUnmounted, ref, useId } from 'vue';
import Icon from './Icon.vue';
import SiteDetails from './SiteDetails.vue';

// A profile's Sites drawer, the same list as in the browser extension's settings: each built-in
// site, then any added by address, with its level picked from a menu that says what each level
// does. A site's name opens what Tamed hides, page rules and a time limit (SiteDetails.vue). The
// extension does the taming and redirecting, and gets every change here through the link. The
// parts of a page picked to hide are picked on the page, from the extension's popup. Every other
// site, at the end, is what happens to the rest, so a profile can let through only the sites it
// allows.
const props = defineProps<{ sites: SiteRule[]; otherSites: OtherSitesLevel; profileName: string }>();
const emit = defineEmits<{ update: [sites: SiteRule[], otherSites: OtherSitesLevel] }>();

const own = computed(() =>
  props.sites.flatMap((site) => {
    const domain = ownSiteDomain(site.recipeId);
    return domain ? [ownSiteRecipe(domain)] : [];
  }),
);
const listed = computed(() => [...recipes, ...own.value]);
const ruleFor = (id: string) => props.sites.find((site) => site.recipeId === id);

const othersDetail: Record<OtherSitesLevel, string> = {
  allowed: "Every site that isn't listed is left alone. Restrict them to let through only the sites you allow.",
  redirected:
    "Every site that isn't listed goes to Seiza's page first, with a way through for a few minutes. Addresses on this computer or your network always load.",
  restricted:
    "Only the listed sites that aren't restricted get through. Every other site is shut until the session ends. Addresses on this computer or your network always load.",
};
// A built-in site with no rule follows every other site, so that's the level it shows.
const levelOf = (id: string) => ruleFor(id)?.level ?? props.otherSites;
const labelOf = (level: SiteLevel) => siteLevels.find((l) => l.id === level)?.label ?? level;
// Each level's lamp, so a long list can be read at a glance.
const lamp: Record<SiteLevel, string> = {
  allowed: '#7c84a3',
  tamed: '#9fe3c9',
  redirected: '#f5c86b',
  restricted: '#ff9f9f',
};

// The edits are the extension's own (packages/core), on this profile's sites alone.
const edit = (change: (list: Profile[]) => Profile[]) =>
  emit('update', change([{ id: 'this', name: '', sites: props.sites }])[0]!.sites, props.otherSites);
// Sites nobody listed have no recipe, so there's nothing to tame on them.
const setOthers = (level: SiteLevel) => {
  if (level !== 'tamed') emit('update', props.sites, level);
};
const setLevel = (recipeId: string, level: SiteLevel) => edit((list) => withSiteLevel(list, 'this', recipeId, level));
const remove = (recipeId: string) => edit((list) => withSiteRemoved(list, 'this', recipeId));

/** What's set on a site beyond its level, under its name. */
function notes(recipe: SiteRecipe) {
  const rule = ruleFor(recipe.id);
  const pages = rule?.paths?.length ?? 0;
  return [
    pages > 0 && `+ ${pages} page ${pages === 1 ? 'rule' : 'rules'}`,
    rule?.limit && `${rule.limit.minutes} min a visit`,
  ]
    .filter((part) => typeof part === 'string')
    .join(' · ');
}

// Which sites are open, to set what Tamed hides, page rules and a time limit.
const expanded = ref(new Set<string>());
const toggleMore = (id: string) => {
  const next = new Set(expanded.value);
  if (!next.delete(id)) next.add(id);
  expanded.value = next;
};

// The level menu, one open at a time: arrow keys move through it, Esc or a click elsewhere
// closes it, and focus goes back to its button.
const others = 'every-other-site';
const menuFor = ref<string>();
const root = ref<HTMLElement>();
const ids = useId();
const triggerOf = (id: string) => root.value?.querySelector<HTMLElement>(`[data-menu="${CSS.escape(id)}"]`);
const itemsOf = () => [...(root.value?.querySelectorAll<HTMLElement>('[role="menu"] [role="menuitemradio"]') ?? [])];

async function openMenu(id: string) {
  if (menuFor.value === id) {
    menuFor.value = undefined;
    return;
  }
  menuFor.value = id;
  await nextTick();
  const items = itemsOf();
  (items.find((item) => item.getAttribute('aria-checked') === 'true') ?? items[0])?.focus();
}
function closeMenu(refocus = true) {
  const id = menuFor.value;
  menuFor.value = undefined;
  if (refocus && id) triggerOf(id)?.focus();
}
function pick(id: string, level: SiteLevel) {
  if (id === others) setOthers(level);
  else setLevel(id, level);
  closeMenu();
}
function menuKey(event: KeyboardEvent) {
  const items = itemsOf();
  const at = items.indexOf(document.activeElement as HTMLElement);
  const to: Record<string, number> = {
    ArrowDown: (at + 1) % items.length,
    ArrowUp: (at - 1 + items.length) % items.length,
    Home: 0,
    End: items.length - 1,
  };
  if (event.key in to) {
    event.preventDefault();
    items[to[event.key]!]?.focus();
  } else if (event.key === 'Escape') {
    // Only the menu closes, not the drawer around it.
    event.stopPropagation();
    closeMenu();
  } else if (event.key === 'Tab') {
    closeMenu(false);
  }
}
function outside(event: PointerEvent) {
  if (menuFor.value && !(event.target as Element | null)?.closest('.picker')) closeMenu(false);
}
onMounted(() => document.addEventListener('pointerdown', outside));
onUnmounted(() => document.removeEventListener('pointerdown', outside));

// Adding a site by its address. One that's built in is already listed.
const draft = ref('');
const found = computed(() => (draft.value.trim() ? siteFor(recipes, draft.value) : undefined));
const problem = computed(() => {
  if (!draft.value.trim()) return '';
  const site = found.value;
  if (!site) return "Use a site's address, like example.com.";
  if (!ownSiteDomain(site.id)) return `${site.name} is built in, so it's listed already.`;
  if (ruleFor(site.id)) return `${site.name} is listed already.`;
  if (!hasRoomForOwnSite({ id: 'this', name: '', sites: props.sites })) {
    return `A profile can have up to ${maxOwnSites} sites of its own.`;
  }
  return '';
});
// A site added while every other site is kept away is one to let through.
function add() {
  const site = found.value;
  if (!site || problem.value) return;
  setLevel(site.id, props.otherSites === 'allowed' ? 'redirected' : 'allowed');
  draft.value = '';
}
</script>

<template>
  <div ref="root" class="editor">
    <ul class="sites">
      <li v-for="recipe in listed" :key="recipe.id" class="site">
        <button
          class="name"
          type="button"
          :aria-expanded="expanded.has(recipe.id)"
          :aria-controls="`${ids}-${recipe.id}`"
          @click="toggleMore(recipe.id)"
        >
          <Icon :name="expanded.has(recipe.id) ? 'down' : 'next'" />
          <span class="what">
            <b>{{ recipe.name }}</b>
            <span v-if="notes(recipe)" class="sub">{{ notes(recipe) }}</span>
          </span>
        </button>
        <div class="picker" @keydown="menuFor === recipe.id && menuKey($event)">
          <button
            class="key level"
            type="button"
            aria-haspopup="menu"
            :aria-expanded="menuFor === recipe.id"
            :aria-label="`What happens to ${recipe.name}: ${labelOf(levelOf(recipe.id))}`"
            :data-menu="recipe.id"
            :style="{ '--l': lamp[levelOf(recipe.id)] }"
            @click="openMenu(recipe.id)"
          >
            <span class="lamp" aria-hidden="true" />
            <span class="current">{{ labelOf(levelOf(recipe.id)) }}</span>
            <Icon name="down" />
          </button>
          <div v-if="menuFor === recipe.id" class="menu" role="menu" :aria-label="`What happens to ${recipe.name}`">
            <button
              v-for="level in siteLevels"
              :key="level.id"
              type="button"
              role="menuitemradio"
              tabindex="-1"
              :aria-checked="levelOf(recipe.id) === level.id"
              @click="pick(recipe.id, level.id)"
            >
              {{ level.label }}<small>{{ level.detail }}</small>
            </button>
          </div>
        </div>
        <div v-if="expanded.has(recipe.id)" :id="`${ids}-${recipe.id}`" class="more">
          <SiteDetails
            :recipe="recipe"
            :rule="ruleFor(recipe.id)"
            :other-sites="otherSites"
            :profile-name="profileName"
            @edit="edit"
          />
          <div v-if="ownSiteDomain(recipe.id)" class="keys">
            <button class="key danger" type="button" @click="remove(recipe.id)">Remove {{ recipe.name }}</button>
          </div>
        </div>
      </li>
      <li class="site others">
        <span class="name static"><b>Every other site</b></span>
        <div class="picker" @keydown="menuFor === others && menuKey($event)">
          <button
            class="key level"
            type="button"
            aria-haspopup="menu"
            :aria-expanded="menuFor === others"
            :aria-label="`What happens to every other site: ${labelOf(otherSites)}`"
            :data-menu="others"
            :style="{ '--l': lamp[otherSites] }"
            @click="openMenu(others)"
          >
            <span class="lamp" aria-hidden="true" />
            <span class="current">{{ labelOf(otherSites) }}</span>
            <Icon name="down" />
          </button>
          <div v-if="menuFor === others" class="menu" role="menu" aria-label="What happens to every other site">
            <button
              v-for="level in otherSiteLevels"
              :key="level.id"
              type="button"
              role="menuitemradio"
              tabindex="-1"
              :aria-checked="otherSites === level.id"
              @click="pick(others, level.id)"
            >
              {{ level.label }}<small>{{ level.detail }}</small>
            </button>
          </div>
        </div>
        <p class="help detail">{{ othersDetail[otherSites] }}</p>
      </li>
    </ul>

    <form class="add" @submit.prevent="add">
      <!-- A field can't draw the frame's corner ticks itself, so a label around it does. -->
      <label class="card box">
        <input v-model="draft" maxlength="253" placeholder="Add a site, like example.com" aria-label="Add a site" />
      </label>
      <button class="key" type="submit" :disabled="!draft.trim() || !!problem"><Icon name="plus" />Add</button>
    </form>
    <p v-if="problem" class="problem">{{ problem }}</p>

    <p class="help">
      Added sites start out Redirected (or Allowed, while every other site is kept away), and the browser asks once to
      let Seiza reach each one, or every site to keep away the ones that aren't listed. To hide part of a page, open the
      site and choose Hide parts of this page in the extension's popup. How sites look with no session running is under
      No session, at the foot of the Profiles page.
    </p>
  </div>
</template>

<style scoped>
.editor {
  display: grid;
  gap: 10px;
}

ul {
  margin: 0;
  padding: 0;
  list-style: none;
}

/* Each site: its name, which opens it, and its level's menu, with what's open under both. */
.site {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  align-items: center;
  gap: 8px 10px;
  padding: 9px 0;
  border-bottom: 1px solid var(--line);
}

/* Every other site closes the list, under a dashed line, with what it does spelled out. */
.others {
  border-top: 1px dashed var(--line);
  border-bottom: 0;
}

.site:nth-last-child(2) {
  border-bottom: 0;
}

.name {
  display: flex;
  align-items: flex-start;
  gap: 7px;
  min-width: 0;
  padding: 0;
  border-radius: 0;
  background: none;
  text-align: left;
}

.name .icon {
  width: 12px;
  margin-top: 3px;
  color: var(--act);
}

.what {
  display: grid;
  min-width: 0;
}

.what b,
.static b {
  overflow: hidden;
  color: var(--starlight);
  font-size: 14px;
  font-weight: 500;
  text-overflow: ellipsis;
  white-space: nowrap;
  transition: color 300ms;
}

button.name:hover b {
  color: #dbe5ff;
}

.sub {
  color: var(--faint);
  font-size: 11.5px;
}

.picker {
  position: relative;
}

/* The level's button: a lamp in its color, the level, and a caret down for its menu. */
.level {
  justify-content: space-between;
  min-width: 124px;
  padding: 5px 8px 5px 10px;
  color: var(--starlight);
}

.level .current {
  flex: 1;
  text-align: left;
}

.level .icon {
  width: 12px;
  color: var(--act);
}

.lamp {
  flex: none;
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: var(--l);
  box-shadow: 0 0 6px var(--l);
}

.menu {
  position: absolute;
  top: calc(100% + 4px);
  right: 0;
  z-index: 2;
  width: 240px;
  padding: 4px;
  border: 1px solid rgb(220 228 255 / 0.18);
  border-radius: 4px;
  background: #121831;
  box-shadow: 0 10px 30px rgb(0 0 0 / 0.5);
  animation: drop 200ms var(--ease);
}

.menu button {
  display: block;
  width: 100%;
  padding: 7px 9px;
  border-radius: 3px;
  background: none;
  color: var(--starlight);
  font-size: 13px;
  text-align: left;
}

.menu button:hover,
.menu button:focus {
  outline: none;
  background: var(--act-fill);
}

.menu small {
  display: block;
  color: var(--dim);
  font-size: 11.5px;
  line-height: 1.4;
}

/* The level it's at now: a glowing edge, like a lit tab. */
.menu button[aria-checked='true'] {
  box-shadow: inset 2px 0 0 var(--glow);
}

.more {
  display: grid;
  gap: 10px;
  grid-column: 1 / -1;
  margin-left: 5px;
}

.keys {
  display: flex;
  padding-left: 14px;
}

.help {
  margin: 0;
  color: var(--dim);
  font-size: 12px;
  line-height: 1.45;
}

.detail {
  grid-column: 1 / -1;
}

.add {
  display: flex;
  gap: 8px;
}

.box {
  display: flex;
  flex: 1;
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

@keyframes drop {
  from {
    opacity: 0;
    translate: 0 -4px;
  }
}

@media (prefers-reduced-motion: reduce) {
  .menu {
    animation: none;
  }
}
</style>
