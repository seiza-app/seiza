<script setup lang="ts">
import type { AppAction, AppRule, InstalledApp } from '@lock-in/core';
import { computed, ref } from 'vue';
import { installedApps } from '../app';
import Icon from './Icon.vue';
import SegmentedControl from './SegmentedControl.vue';

// A profile's Apps drawer: apps to close or hide while it runs, each with Close or Hide (Hide only
// on macOS and Windows), picked from the apps installed on this computer.
const props = defineProps<{ apps: AppRule[]; canHide: boolean }>();
const emit = defineEmits<{ 'update:apps': [apps: AppRule[]] }>();

const actionOptions: { id: AppAction; label: string; title: string }[] = [
  { id: 'close', label: 'Close', title: 'Quit the app' },
  { id: 'hide', label: 'Hide', title: 'Keep it running with its windows out of sight' },
];

// The installed apps are read once, when the list is first opened.
const picking = ref(false);
const installed = ref<InstalledApp[]>();
const search = ref('');

async function startPicking() {
  picking.value = true;
  installed.value ??= await installedApps();
}

const choices = computed(() => {
  const query = search.value.trim().toLowerCase();
  return (installed.value ?? []).filter(
    (app) => !props.apps.some((rule) => rule.path === app.path) && app.name.toLowerCase().includes(query),
  );
});

function add(app: InstalledApp) {
  emit('update:apps', [...props.apps, { name: app.name, path: app.path, action: 'close' }]);
  picking.value = false;
  search.value = '';
}

const remove = (path: string) =>
  emit(
    'update:apps',
    props.apps.filter((rule) => rule.path !== path),
  );

const setAction = (path: string, action: AppAction) =>
  emit(
    'update:apps',
    props.apps.map((rule) => (rule.path === path ? { ...rule, action } : rule)),
  );
</script>

<template>
  <div class="editor">
    <ul v-if="apps.length" class="rules">
      <li v-for="rule in apps" :key="rule.path">
        <span class="name" :title="rule.path">{{ rule.name }}</span>
        <SegmentedControl
          v-if="canHide"
          class="action"
          :label="`What happens to ${rule.name}`"
          :options="actionOptions"
          :model-value="rule.action"
          @update:model-value="setAction(rule.path, $event)"
        />
        <button class="key" type="button" :aria-label="`Remove ${rule.name}`" @click="remove(rule.path)">Remove</button>
      </li>
    </ul>
    <p v-else class="help">No apps yet.</p>

    <template v-if="picking">
      <!-- A field can't draw the frame's corner ticks itself, so a label around it does. -->
      <label class="card box">
        <input v-model="search" type="search" placeholder="Search apps" aria-label="Search apps" />
      </label>
      <p v-if="!installed" class="help">Looking for apps…</p>
      <ul v-else class="choices">
        <li v-for="app in choices" :key="app.path">
          <button type="button" class="choice" :title="app.path" @click="add(app)">{{ app.name }}</button>
        </li>
        <li v-if="!choices.length" class="help">No apps match.</li>
      </ul>
      <div class="keys"><button class="key" type="button" @click="picking = false">Cancel</button></div>
    </template>
    <div v-else class="keys">
      <button class="key" type="button" @click="startPicking"><Icon name="plus" />Add an app</button>
    </div>

    <!-- Hide is only offered on macOS and Windows, which can hide or minimize any app's windows. -->
    <p class="help">
      When a session with this profile starts, each app here is {{ canHide ? 'closed or hidden' : 'closed' }}, and again
      whenever it's opened during the session.
      <template v-if="canHide">
        Close quits it, as its own Quit does, so it can ask to save first. Hide leaves it running, with its windows out
        of sight.
      </template>
      <template v-else>Close asks it to quit.</template>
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

.rules li {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px 0;
  border-bottom: 1px solid var(--line);
  font-size: 14px;
}

.name {
  flex: 1;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.action {
  width: 130px;
}

.help {
  margin: 0;
  color: var(--dim);
  font-size: 12px;
  line-height: 1.45;
}

.box {
  display: flex;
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

.choices {
  max-height: 200px;
  overflow-y: auto;
  scrollbar-width: thin;
}

.choice {
  width: 100%;
  padding: 7px 8px;
  border-radius: 3px;
  background: none;
  color: var(--act);
  font-size: 13.5px;
  text-align: left;
}

.choice:hover {
  background: var(--act-fill);
  color: var(--starlight);
}

.keys {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}
</style>
