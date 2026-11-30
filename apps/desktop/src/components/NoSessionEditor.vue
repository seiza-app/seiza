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
import Icon from './Icon.vue';
import TimeLimit from './TimeLimit.vue';
import ToggleSwitch from './ToggleSwitch.vue';

// The No session drawer: how sites look with no session running, whichever profile is used, the
// same as the extension's No session settings (NoSessionSection.vue). Any site can be tamed all
// the time, with toggles of its own, and given a time limit on visits. The parts of a page picked
// to hide (on the page, from the extension's popup) are listed too, since they're hidden whenever
// the site is tamed, and can be shown again, except during a Hard session. The extension gets
// every change through the link.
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
// What's set for each site, under its name, so the list reads at a glance.
const summary = (recipe: SiteRecipe) => {
  const site = settingsOf(recipe);
  const hidden = site?.hidden?.length ?? 0;
  return [
    site?.allTheTime && 'Tamed',
    site?.limit && `${site.limit.minutes} min a visit`,
    hidden > 0 && `${hidden} ${hidden === 1 ? 'part' : 'parts'} hidden`,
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
    <ul class="sites">
      <li v-for="recipe in listed" :key="recipe.id">
        <button
          class="row"
          type="button"
          :aria-expanded="expanded.has(recipe.id)"
          :aria-controls="`no-session-${recipe.id}`"
          @click="toggleOpen(recipe.id)"
        >
          <Icon :name="expanded.has(recipe.id) ? 'down' : 'next'" />
          <span class="what">
            <b>{{ recipe.name }}</b>
            <span class="sub">{{ summary(recipe) || 'Left as it is' }}</span>
          </span>
        </button>
        <div v-if="expanded.has(recipe.id)" :id="`no-session-${recipe.id}`" class="details">
          <ToggleSwitch
            :label="`Tame ${recipe.name} all the time`"
            :model-value="!!settingsOf(recipe)?.allTheTime"
            @update:model-value="setAlways(recipe, $event)"
          />
          <template v-if="settingsOf(recipe)?.allTheTime && recipe.toggles.length">
            <ToggleSwitch
              v-for="toggle in recipe.toggles"
              :key="toggle.id"
              class="sub-toggle"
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
            <p class="heading">Hidden on the page, whenever it's tamed</p>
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
.help {
  margin: 10px 0 0;
  color: var(--dim);
  font-size: 12px;
  line-height: 1.45;
}

ul {
  margin: 0;
  padding: 0;
  list-style: none;
}

.sites > li {
  border-bottom: 1px solid var(--line);
}

/* A site's name, which opens what's set for it, with what that is under it. */
.row {
  display: flex;
  align-items: flex-start;
  gap: 8px;
  width: 100%;
  padding: 9px 0;
  border-radius: 0;
  background: none;
  text-align: left;
}

.row .icon {
  width: 12px;
  margin-top: 3px;
  color: var(--act);
}

.what {
  display: grid;
  min-width: 0;
}

.what b {
  color: var(--starlight);
  font-size: 14px;
  font-weight: 500;
  transition: color 300ms;
}

.row:hover b {
  color: #dbe5ff;
}

.sub {
  color: var(--faint);
  font-size: 11.5px;
}

.details {
  display: grid;
  gap: 8px;
  margin: 0 0 12px 5px;
  padding: 2px 0 2px 14px;
  border-left: 1px solid var(--line);
}

.details :deep(.toggle) {
  font-size: 13.5px;
}

.sub-toggle {
  padding-left: 12px;
}

.hidden {
  display: grid;
  gap: 6px;
}

.heading {
  margin: 0;
  color: var(--dim);
  font-size: 13px;
}

.hidden li {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  font-size: 13px;
}

.hidden li span {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.hidden .help {
  margin: 0;
}
</style>
