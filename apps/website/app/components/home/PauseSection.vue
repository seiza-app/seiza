<script setup lang="ts">
// The redirect page's five minutes, counting down from the first time you reach this section.
const WAIT = 300;
const section = ref<HTMLElement>();
const left = ref(WAIT);
// What the real page would do, said under the buttons once one is pressed.
const NOTES = {
  none: '',
  back: 'Back to what you were doing. On the real page, this goes back a page, or closes the tab.',
  go: 'On the real page, this opens Reddit for your 5 minutes.',
};
const note = ref<keyof typeof NOTES>('none');
const clock = computed(() => `${Math.floor(left.value / 60)}:${String(left.value % 60).padStart(2, '0')}`);

let timer: ReturnType<typeof setTimeout> | undefined;
let watcher: IntersectionObserver | undefined;

function start() {
  const started = Date.now();
  const step = () => {
    left.value = Math.max(0, WAIT - Math.floor((Date.now() - started) / 1000));
    if (left.value) timer = setTimeout(step, 1000);
  };
  step();
}

onMounted(() => {
  watcher = new IntersectionObserver(
    ([entry]) => {
      if (!entry?.isIntersecting) return;
      watcher?.disconnect();
      start();
    },
    { root: document.getElementById('scroller'), threshold: 0.25 },
  );
  watcher.observe(section.value!);
});

onBeforeUnmount(() => {
  watcher?.disconnect();
  clearTimeout(timer);
});
</script>

<template>
  <section id="pause" ref="section" data-name="Pause">
    <div class="two">
      <div>
        <p class="kicker mono reveal"><b>02</b> · The redirect page</p>
        <h2 class="reveal" style="--d: 80ms">A pause before the scroll</h2>
        <p class="lede reveal" style="--d: 160ms">
          Visits to a redirected site go to a calm Seiza page first. Focus for five minutes, read your own if-then plan,
          or open one of your links. If you still need the site once the wait is up, take a few minutes on it. Or don't:
          <em>Not now</em> is always right there.
        </p>
        <p class="source reveal" style="--d: 240ms">
          <b>Why a pause works.</b> In a six-week field study of a pause-before-opening app, people opened the apps they
          chose 57% less. The easy way out mattered most; the wait helped too. (Grüning et al., 2023. One study, so a
          modest finding.)
        </p>
      </div>

      <div class="pause-card hud glass reveal" style="--d: 200ms">
        <div class="top">
          <span class="brand"><span>✦</span> Seiza · <b>Writing</b></span>
          <span class="tries mono"><i aria-hidden="true"></i>First try at Reddit today</span>
        </div>
        <h3>Focus for 5 minutes first</h3>
        <p class="sub">If you still want Reddit after that, go right ahead.</p>
        <p class="dest">reddit.com/r/all</p>
        <p class="time" role="timer">{{ clock }}</p>
        <figure class="plan">
          <figcaption class="mono">Your plan</figcaption>
          <p>When I want to scroll, I'll write one paragraph first.</p>
        </figure>
        <ul class="links">
          <li class="key">My draft ↗ <span>docs.example.com</span></li>
          <li class="key">Reading list ↗ <span>example.com</span></li>
        </ul>
        <div class="actions">
          <button class="key primary" type="button" @click="note = 'back'">Not now</button>
          <button class="key go" type="button" :disabled="left > 0" @click="note = 'go'">
            <i :style="{ transform: `scaleX(${1 - left / WAIT})` }" aria-hidden="true"></i><b>Go to Reddit</b>
          </button>
        </div>
        <p class="hint">Going on gives you 5 minutes on Reddit.</p>
        <p class="pause-note" aria-live="polite">{{ NOTES[note] }}</p>
      </div>
    </div>
  </section>
</template>
