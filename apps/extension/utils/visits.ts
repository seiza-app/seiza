import { findRecipe, maxLimitMinutes, siteRecipes, type Visit } from '@lock-in/core';
import { recipes } from '@lock-in/recipes';

// Time limits on visits (packages/core/src/visitLimit.ts). A visit is one tab's time on a site:
// it starts when the tab first shows the site with a limit on it, and ends when the tab leaves
// the site or closes. Reloading, or moving between the site's pages, is the same visit. The
// background keeps them, since a page can't know its tab, and they last until the browser closes.

const visitMessage = 'lock-in:visit';
const breakMessage = 'lock-in:break';

/** Each tab's visit, by tab id. */
const tabVisits = storage.defineItem<Record<string, { recipeId: string; startedAt: number }>>('session:tabVisits', {
  fallback: {},
});

/** When each site's latest break ends, by recipe id. */
const siteBreaks = storage.defineItem<Record<string, number>>('session:siteBreaks', { fallback: {} });

/** This tab's visit to a site, started now if it hasn't one yet, with the site's break. From a content script. */
export async function visitFor(recipeId: string): Promise<Visit | undefined> {
  return browser.runtime.sendMessage({ type: visitMessage, recipeId });
}

/** Starts a break on a site, in every tab, until `until`. From a content script. */
export async function startBreak(recipeId: string, until: number): Promise<void> {
  await browser.runtime.sendMessage({ type: breakMessage, recipeId, until });
}

// Changes run one at a time, so two tabs asking at once can't undo each other.
let queue: Promise<unknown> = Promise.resolve();
function inTurn<T>(change: () => Promise<T>): Promise<T> {
  const next = queue.then(change);
  queue = next.catch((error) => console.error('Seiza: could not keep track of visits', error));
  return next;
}

/**
 * Answers a content script asking for its visit or starting a break. Returns undefined for any
 * other message, or a promise of the reply.
 */
export function handleVisitMessage(message: unknown, tabId: number | undefined): Promise<unknown> | undefined {
  const ask = message as { type?: unknown; recipeId?: unknown; until?: unknown } | null;
  if (tabId === undefined || typeof ask?.recipeId !== 'string') return undefined;
  const recipeId = ask.recipeId;

  if (ask.type === visitMessage) {
    return inTurn(async () => {
      const [visits, breaks] = await Promise.all([tabVisits.getValue(), siteBreaks.getValue()]);
      let visit = visits[tabId];
      if (visit?.recipeId !== recipeId) {
        visit = { recipeId, startedAt: Date.now() };
        await tabVisits.setValue({ ...visits, [tabId]: visit });
      }
      const breakUntil = breaks[recipeId];
      return breakUntil ? { startedAt: visit.startedAt, breakUntil } : { startedAt: visit.startedAt };
    });
  }
  if (ask.type === breakMessage && typeof ask.until === 'number' && Number.isFinite(ask.until)) {
    const until = ask.until;
    return inTurn(async () => {
      const now = Date.now();
      // Breaks that are over are dropped, and none is ever set further off than the longest one.
      const live = Object.entries(await siteBreaks.getValue()).filter(([, end]) => end > now);
      const kept = Math.min(until, now + maxLimitMinutes * 60_000);
      const current = Object.fromEntries(live);
      await siteBreaks.setValue({ ...current, [recipeId]: Math.max(current[recipeId] ?? 0, kept) });
    });
  }
  return undefined;
}

/** Ends a tab's visit when the tab leaves its site or closes. Called from the background. */
export function watchVisits(): void {
  // Only from inside a turn.
  const end = async (tabId: number) => {
    const visits = await tabVisits.getValue();
    if (!(tabId in visits)) return;
    const { [tabId]: _ended, ...rest } = visits;
    await tabVisits.setValue(rest);
  };

  browser.tabs.onRemoved.addListener((tabId) => void inTurn(() => end(tabId)));
  browser.tabs.onUpdated.addListener((tabId, change, tab) => {
    if (change.url === undefined && change.status !== 'loading') return;
    void inTurn(async () => {
      const visit = (await tabVisits.getValue())[tabId];
      if (!visit) return;
      // Seiza can read the address of a tab on a site it reaches, which every limited site is.
      // One it can't read is somewhere else.
      const [profileList, sites] = await Promise.all([profiles.getValue(), siteSettings.getValue()]);
      const here = tab.url && findRecipe(siteRecipes(recipes, profileList, sites), tab.url);
      if (!here || here.id !== visit.recipeId) await end(tabId);
    });
  });
}
