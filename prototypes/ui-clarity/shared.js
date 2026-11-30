// Shared by the three UI clarity concepts: the same made-up content (the starter profiles, Writing's
// sites, Settings), a few line icons, and the screen switch the compare page (index.html) sends.
window.Seiza = {
  stars: 41,
  stardust: 3920,
  today: { date: 'Monday, November 30', quote: 'In calmness heaven and earth seem greater.', by: 'Chinese proverb' },
  profiles: [
    { id: 'writing', name: 'Writing', color: '#f5c86b', length: '45 min', strictness: 'Gentle', sites: 6, stars: 12 },
    {
      id: 'deep-work',
      name: 'Deep Work',
      color: '#cfe0ff',
      length: '50 min',
      strictness: 'Medium',
      sites: 8,
      stars: 23,
    },
    { id: 'wind-down', name: 'Wind Down', color: '#b9a7f5', length: 'No timer', strictness: '', sites: 3, stars: 6 },
  ],
  levels: [
    { id: 'allowed', label: 'Allowed', help: 'Left alone.' },
    { id: 'tamed', label: 'Tamed', help: 'Stays open, with the distracting parts hidden, like feeds and Shorts.' },
    {
      id: 'redirected',
      label: 'Redirected',
      help: 'Sends you to a Seiza page first, with a way through for a few minutes.',
    },
    { id: 'restricted', label: 'Restricted', help: 'Shut, with no way through until the session ends.' },
  ],
  sites: [
    {
      name: 'Reddit',
      level: 'tamed',
      toggles: ['Hide the home feed', 'Hide Popular', 'Hide comments'],
      limit: '10 min a visit',
    },
    { name: 'YouTube', level: 'tamed', toggles: ['Hide Shorts', 'Hide recommendations', 'Hide comments'], pages: 1 },
    { name: 'X', level: 'redirected', toggles: ['Hide the For You feed', 'Hide trends'] },
    { name: 'Instagram', level: 'restricted', toggles: ['Hide Reels', 'Hide Explore'] },
    { name: 'TikTok', level: 'restricted', toggles: [] },
    { name: 'Facebook', level: 'tamed', toggles: ['Hide the feed', 'Hide Reels'] },
  ],
  panels: [
    { id: 'timer', label: 'Timer', icon: 'clock', value: '45 min · Gentle' },
    { id: 'apps', label: 'Apps', icon: 'apps', value: 'Slack hidden' },
    { id: 'sites', label: 'Sites', icon: 'globe', value: '6 sites · others allowed' },
    { id: 'redirect', label: 'Redirect', icon: 'turn', value: '30 sec wait · 5 min pass' },
    { id: 'plan', label: 'Plan', icon: 'plan', value: 'If I open Reddit, I write one line' },
    { id: 'profile', label: 'Name & star', icon: 'star', value: 'Writing' },
  ],
};

// Line icons, drawn on a 16 × 16 grid.
const paths = {
  sky: 'M8 1.5 9.4 6.6 14.5 8 9.4 9.4 8 14.5 6.6 9.4 1.5 8 6.6 6.6Z',
  week: 'M2.5 13.5V9M6 13.5V5M9.5 13.5V7.5M13 13.5V3',
  profiles: 'M2.5 4.5h11M2.5 8h11M2.5 11.5h11M5 3v3M10.5 6.5v3M7 10v3',
  settings:
    'M8 5.6a2.4 2.4 0 1 0 0 4.8 2.4 2.4 0 0 0 0-4.8ZM8 1.5v2M8 12.5v2M1.5 8h2M12.5 8h2M3.4 3.4l1.4 1.4M11.2 11.2l1.4 1.4M3.4 12.6l1.4-1.4M11.2 4.8l1.4-1.4',
  clock: 'M8 2a6 6 0 1 0 0 12A6 6 0 0 0 8 2ZM8 4.8V8l2.2 1.4',
  apps: 'M2.5 2.5h4v4h-4zM9.5 2.5h4v4h-4zM2.5 9.5h4v4h-4zM9.5 9.5h4v4h-4z',
  globe:
    'M8 2a6 6 0 1 0 0 12A6 6 0 0 0 8 2ZM2 8h12M8 2c1.8 1.7 2.6 3.7 2.6 6S9.8 12.3 8 14M8 2C6.2 3.7 5.4 5.7 5.4 8s.8 4.3 2.6 6',
  turn: 'M3 13V7.5A3 3 0 0 1 6 4.5h7M10 1.5l3 3-3 3',
  plan: 'M2.5 4h2M2.5 8h2M2.5 12h2M7 4h6.5M7 8h6.5M7 12h4',
  star: 'M8 2l1.8 3.9 4.2.5-3.1 2.9.8 4.2L8 11.4 4.3 13.5l.8-4.2L2 6.4l4.2-.5Z',
  moon: 'M12.8 10A5.5 5.5 0 0 1 6 3.2 5.5 5.5 0 1 0 12.8 10Z',
  pass: 'M2.5 5.5h11v5h-11zM6 5.5v5',
  sat: 'M4.5 11.5l-2 2M6.5 4.5l5 5M9 2l5 5-2 2-5-5ZM4 7l5 5-2 2-5-5Z',
  link: 'M6.5 9.5l3-3M5 7.5 3.5 9a2.5 2.5 0 0 0 3.5 3.5L8.5 11M7.5 5 9 3.5A2.5 2.5 0 0 1 12.5 7L11 8.5',
  quote: 'M3 9.5c0-2.5 1-4 3-5M8.5 9.5c0-2.5 1-4 3-5M3 9.5h2.5V12H3zM8.5 9.5H11V12H8.5z',
  sync: 'M13 6A5 5 0 0 0 3.6 4.5M3 10a5 5 0 0 0 9.4 1.5M3 2v3h3M13 14v-3h-3',
  box: 'M2.5 5 8 2l5.5 3v6L8 14l-5.5-3ZM2.5 5 8 8l5.5-3M8 8v6',
  update: 'M8 13V3M4 7l4-4 4 4',
  help: 'M8 2a6 6 0 1 0 0 12A6 6 0 0 0 8 2ZM6.3 6.2A1.8 1.8 0 0 1 9.8 6.6c0 1.2-1.8 1.5-1.8 2.6M8 11.2v.1',
  chev: 'M6 3.5 10.5 8 6 12.5',
  back: 'M10 3.5 5.5 8 10 12.5',
  down: 'M3.5 6 8 10.5 12.5 6',
  plus: 'M8 3v10M3 8h10',
  play: 'M5 3.5v9l7-4.5Z',
};
window.icon = (name, cls = '') =>
  `<svg class="i ${cls}" viewBox="0 0 16 16" aria-hidden="true"><path d="${paths[name]}"/></svg>`;

// The screen comes from ?screen= or a message from the compare page.
window.onScreen = function (show) {
  addEventListener('message', (event) => event.data && event.data.screen && show(event.data.screen));
  show(new URLSearchParams(location.search).get('screen') || 'sky');
};

// The night sky behind every concept, from the earlier redesign prototypes.
window.startSky = () => LockSky(document.getElementById('sky'), { nebula: 0.2, haze: 0.5 });
