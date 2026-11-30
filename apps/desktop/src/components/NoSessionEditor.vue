<script setup lang="ts">
import type { ProfileSummary, SiteRecipe, SiteSettings, VisitLimit } from '@lock-in/core';
import {
  allTheTimeToggles,
  ownSiteDomain,
  ownSiteRecipe,
  siteSettingsFor,
  withAllTheTime,
  withAllTheTimeLimit,
  withAllTheTimeToggle,
  withHiddenPartRemoved,
} from '@lock-in/core';
import { recipes } from '@lock-in/recipes';
import { computed, ref } from 'vue';
import TimeLimit from './TimeLimit.vue';
import ToggleSwitch from './ToggleSwitch.vue';

// How sites look with no session running, whichever profile is used, the same as the extension's
// No session settings (NoSessionSection.vue): any site can be tamed all the time, with toggles of
// its own, and given a time limit on visits. The parts of a page picked to hide (on the page, from
// the extension's popup) are listed too, since they're hidden whenever the site is tamed, and can
// be shown again, except during a Hard session. The extension gets every change through the link.
const props = defineProps<{ settings: SiteSettings[]; profiles: ProfileSummary[]; locked: boolean }>();
const emit = defineEmits<{ update: [settings: SiteSettings[]] }>();

// The built-in sites, then any added by address to a profile or here.
const listed = computed<SiteRecipe[]>(() => {
  const ids = [
    ...props.profiles.flatMap((p) => p.sites.map((s) => s.recipeId)),
    ...props.settings.map((s) => s.recipeId),
  ];
  return [...recipes, ...[...new Set(ids.flatMap((id) => ownSiteDomain(id) ?? []))].map(ownSiteRecipe)];
});
const settingsOf = (recipe: SiteRecipe) => siteSettingsFor(props.settings, recipe.id);
// Only sites with something set show their details, so the list stays short.
const summary = (recipe: SiteRecipe) => {
  const site = settingsOf(recipe);
  return [
    site?.allTheTime && 'tamed',
    site?.limit && `${site.limit.minutes} min a visit`,
    site?.hidden?.length && `${site.hidden.length} hidden`,
  ]
    .filter((part) => typeof part === 'string')
    .join(' · ');
};

const expanded = ref(new Set<string>());
const toggleOpen = (id: string) => {
  const next = new Set(expanded.value);
  if (!next.delete(id)) next.add(id);
  expanded.value = next;
};

const save = (change: (list: SiteSettings[]) => SiteSettings[]) => emit('update', change(props.settings));
const setAlways = (recipe: SiteRecipe, on: boolean) => save((list) => withAllTheTime(list, recipe.id, on));
const setToggle = (recipe: SiteRecipe, toggleId: string, value: boolean) =>
  save((list) => withAllTheTimeToggle(list, recipe.id, toggleId, value));
const setLimit = (recipe: SiteRecipe, limit: VisitLimit | undefined) =>
  save((list) => withAllTheTimeLimit(list, recipe.id, limit));
const showAgain = (recipe: SiteRecipe, selector: string) =>
  save((list) => withHiddenPartRemoved(list, recipe.id, selector));
</script>

<template>
  <div class="editor">
    <p class="help intro">
      How sites look when no session is running, whichever profile you use. Tame a site all the time to keep its feeds
      hidden every day, or give each visit a time limit. In a session, its profile's settings apply instead.
    </p>
    <ul class="sites">
      <li v-for="recipe in listed" :key="recipe.id">
        <button class="row" type="button" :aria-expanded="expanded.has(recipe.id)" @click="toggleOpen(recipe.id)">
          <b>{{ recipe.name }}</b>
          <span class="mono">{{ summary(recipe) || 'Left as it is' }}</span>
          <span class="mono open">{{ expanded.has(recipe.id) ? 'Less' : 'More' }}</span>
        </button>
        <div v-if="expanded.has(recipe.id)" class="details">
          <ToggleSwitch
            :label="`Tame ${recipe.name} all the time`"
            :model-value="!!settingsOf(recipe)?.allTheTime"
            @update:model-value="setAlways(recipe, $event)"
          />
          <template v-if="settingsOf(recipe)?.allTheTime && recipe.toggles.length">
            <ToggleSwitch
              v-for="toggle in recipe.toggles"
              :key="toggle.id"
              class="sub"
              :label="toggle.label"
              :model-value="allTheTimeToggles(recipe, settingsOf(recipe))[toggle.id] ?? false"
              @update:model-value="setToggle(recipe, toggle.id, $event)"
            />
          </template>
          <TimeLimit
            :site-name="recipe.name"
            when="with no session running"
            :model-value="settingsOf(recipe)?.limit"
            @update:model-value="setLimit(recipe, $event)"
          />
          <div v-if="settingsOf(recipe)?.hidden?.length" class="hidden">
            <p class="mono">Hidden on the page, whenever it's tamed</p>
            <ul>
              <li v-for="part in settingsOf(recipe)?.hidden" :key="part.selector">
                <span :title="part.selector">{{ part.label || part.selector }}</span>
                <button
                  class="key"
                  type="button"
                  :disabled="locked"
                  :aria-label="`Show ${part.label || part.selector} again`"
                  @click="showAgain(recipe, part.selector)"
                >
                  Show again
                </button>
              </li>
            </ul>
            <p v-if="locked" class="help">During this Hard session, parts can be hidden but not shown again.</p>
          </div>
        </div>
      </li>
    </ul>
    <p class="help">
      To hide part of a page, open the site and choose Hide parts of this page in the extension's popup.
    </p>
  </div>
</template>

<style scoped>
.editor {
  padding: 4px 12px 12px;
}

.intro {
  margin: 10px 0 6px;
}

.help {
  margin: 8px 0 0;
  color: var(--faint);
  font-size: 11.5px;
}

ul {
  margin: 0;
  padding: 0;
  list-style: none;
}

.sites > li {
  border-bottom: 1px solid var(--line);
}

.row {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto auto;
  align-items: baseline;
  gap: 10px;
  width: 100%;
  padding: 10px 0;
  border-radius: 0;
  background: none;
  font-size: 13px;
  text-align: left;
}

.row b {
  font-weight: 500;
}

.row:hover .open,
.row[aria-expanded='true'] .open {
  color: var(--starlight);
}

.details {
  display: grid;
  gap: 4px;
  margin: 0 0 12px;
  padding: 2px 0 0 12px;
  border-left: 1px solid var(--line);
}

.sub {
  padding-left: 12px;
}

.hidden {
  display: grid;
  gap: 6px;
  margin-top: 6px;
}

.hidden .mono {
  margin: 0;
}

.hidden li {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  font-size: 12.5px;
}

.hidden li span {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.key:disabled {
  cursor: default;
  opacity: 0.4;
}
</style>
