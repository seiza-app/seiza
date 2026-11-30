<script setup lang="ts">
import type { OtherSitesLevel, Profile, SiteLevel, SiteRecipe, SiteRule, VisitLimit } from '@lock-in/core';
import {
  isLooser,
  maxPathLength,
  maxPathRules,
  normalizePath,
  ownSiteDomain,
  resolveToggles,
  siteLevels,
  withPathRuleRemoved,
  withPathRules,
  withProfileToggle,
  withSiteLimit,
} from '@lock-in/core';
import { computed, ref } from 'vue';
import Icon from './Icon.vue';
import SegmentedControl from './SegmentedControl.vue';
import TimeLimit from './TimeLimit.vue';
import ToggleSwitch from './ToggleSwitch.vue';

// One site opened in a profile's Sites drawer, the same as under each site in the extension's
// settings: what Tamed hides, page rules that give part of the site its own level, and a time
// limit on visits. Each change is one of the extension's own edits (packages/core), on this
// profile alone.
const props = defineProps<{
  recipe: SiteRecipe;
  rule: SiteRule | undefined;
  otherSites: OtherSitesLevel;
  profileName: string;
}>();
const emit = defineEmits<{ edit: [change: (list: Profile[]) => Profile[]] }>();

const level = computed(() => props.rule?.level ?? props.otherSites);
const pages = computed(() => props.rule?.paths ?? []);
const levels = computed(() => [level.value, ...pages.value.map((page) => page.level)]);

// Toggles matter whenever any part of the site is tamed; a time limit whenever any is open.
const tamed = computed(() => props.recipe.toggles.length > 0 && levels.value.includes('tamed'));
const open = computed(() => levels.value.some((l) => !isLooser('tamed', l)));
const values = computed(() => resolveToggles(props.recipe, props.rule));
const setToggle = (toggleId: string, value: boolean) =>
  emit('edit', (list) => withProfileToggle(list, 'this', props.recipe.id, toggleId, value));
const setLimit = (limit: VisitLimit | undefined) =>
  emit('edit', (list) => withSiteLimit(list, 'this', props.recipe.id, limit));

const levelOptions = computed(() =>
  siteLevels.map((l) => ({
    id: l.id,
    label: l.label,
    disabled: l.id === 'tamed' && props.recipe.toggles.length === 0 && !ownSiteDomain(props.recipe.id),
  })),
);
const setPage = (paths: string[], pageLevel: SiteLevel) =>
  emit('edit', (list) => withPathRules(list, 'this', props.recipe.id, paths, pageLevel));
const removePage = (path: string) => emit('edit', (list) => withPathRuleRemoved(list, 'this', props.recipe.id, path));

// A new page goes the other way from its site: redirected inside an open site, allowed inside a
// closed one. Suggested pages, like Shorts, only make sense while the rest of the site is open.
const siteClosed = computed(() => isLooser('tamed', level.value));
const has = (path: string) => pages.value.some((page) => page.path.toLowerCase() === path.toLowerCase());
const suggestions = computed(() =>
  siteClosed.value ? [] : (props.recipe.pages ?? []).filter((page) => !page.paths.every(has)),
);
const full = computed(() => pages.value.length >= maxPathRules);

const draft = ref('');
const invalid = computed(() => draft.value.trim() !== '' && !normalizePath(draft.value));
function addPage() {
  if (!draft.value.trim() || invalid.value) return;
  setPage([draft.value], siteClosed.value ? 'allowed' : 'redirected');
  draft.value = '';
}
</script>

<template>
  <div class="details">
    <div v-if="tamed" class="part">
      <p class="heading">While it's tamed</p>
      <ToggleSwitch
        v-for="toggle in recipe.toggles"
        :key="toggle.id"
        :label="toggle.label"
        :model-value="values[toggle.id] ?? false"
        @update:model-value="setToggle(toggle.id, $event)"
      />
    </div>
    <p v-else-if="recipe.toggles.length" class="help">
      What Tamed hides on {{ recipe.name }} can be picked here while part of it is tamed.
    </p>

    <div class="part">
      <p class="heading">Page rules</p>
      <ul v-if="pages.length" class="pages" :aria-label="`${recipe.name} pages`">
        <li v-for="page in pages" :key="page.path">
          <code :title="page.path">{{ page.path === '/' ? '/ (home page)' : page.path }}</code>
          <button class="key" type="button" :aria-label="`Remove ${page.path}`" @click="removePage(page.path)">
            Remove
          </button>
          <SegmentedControl
            class="levels"
            :label="`What happens to ${recipe.name} ${page.path}`"
            :options="levelOptions"
            :model-value="page.level"
            @update:model-value="setPage([page.path], $event)"
          />
        </li>
      </ul>
      <p v-else class="help">None yet. A page rule gives part of {{ recipe.name }} its own level, like /r/all.</p>
      <div v-if="!full" class="suggestions">
        <button
          v-for="page in suggestions"
          :key="page.label"
          class="key"
          type="button"
          :title="page.paths.join(', ')"
          @click="setPage(page.paths, 'redirected')"
        >
          <Icon name="plus" />Redirect {{ page.label }}
        </button>
      </div>
      <form v-if="!full" class="add" @submit.prevent="addPage">
        <!-- A field can't draw the frame's corner ticks itself, so a label around it does. -->
        <label class="card box">
          <input
            v-model="draft"
            :maxlength="maxPathLength"
            :aria-label="`Page on ${recipe.name}`"
            :aria-invalid="invalid"
            placeholder="/path, like /r/all"
          />
        </label>
        <button class="key" type="submit" :disabled="!draft.trim() || invalid"><Icon name="plus" />Add page</button>
      </form>
      <p v-if="invalid" class="problem">Use a path like /r/all, without ? or #.</p>
    </div>

    <div v-if="open" class="part">
      <TimeLimit
        :site-name="recipe.name"
        :when="`in ${profileName}`"
        :model-value="rule?.limit"
        @update:model-value="setLimit"
      />
    </div>
  </div>
</template>

<style scoped>
.details {
  display: grid;
  gap: 4px;
  padding: 2px 0 2px 14px;
  border-left: 1px solid var(--line);
}

.part {
  display: grid;
  gap: 8px;
  padding: 8px 0;
}

.part + .part {
  border-top: 1px dashed var(--line);
}

.heading {
  margin: 0;
  color: var(--dim);
  font-size: 13px;
}

.part :deep(.toggle) {
  font-size: 13.5px;
}

.help {
  margin: 0;
  color: var(--dim);
  font-size: 12px;
  line-height: 1.45;
}

.pages {
  display: grid;
  gap: 10px;
  margin: 0;
  padding: 0;
  list-style: none;
}

.pages li {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  align-items: center;
  gap: 6px;
}

code {
  overflow: hidden;
  color: var(--starlight);
  font: 12.5px var(--mono);
  text-overflow: ellipsis;
  white-space: nowrap;
}

.levels {
  grid-column: 1 / -1;
}

.suggestions {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.suggestions:empty {
  display: none;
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
  padding: 6px 10px;
  border: 0;
  outline: 0;
  background: none;
  color: var(--starlight);
  font: 13px var(--mono);
}

input::placeholder {
  color: var(--faint);
  font-family: system-ui, sans-serif;
}

.problem {
  margin: 0;
  color: #ffb3a8;
  font-size: 12px;
}
</style>
