import { starterProfiles, type Profile, type SiteSettings } from '@lock-in/core';
import type { Page } from 'puppeteer';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { controlPage, launch, openPopup, setStored, startSession, text, urls, type TestBrowser } from './harness';

// Time limits on visits (packages/core/src/visitLimit.ts). The shortest limit is a minute, so
// these move a visit's start back in the background's session storage instead of waiting, then
// show the tab again, which makes it check.

const overlayText = (page: Page) =>
  page.evaluate(() => document.querySelector('lock-in-pause')?.shadowRoot?.textContent ?? null);
const clockText = (page: Page) =>
  page.evaluate(() => document.querySelector('lock-in-clock')?.shadowRoot?.textContent ?? null);

type TabVisits = Record<string, { recipeId: string; startedAt: number }>;

describe('time limits', () => {
  let t: TestBrowser;
  let control: Page;

  const session = (key: string) =>
    control.evaluate(
      (k) => (globalThis as unknown as { chrome: typeof browser }).chrome.storage.session.get(k).then((r) => r[k]),
      key,
    ) as Promise<unknown>;

  /** Moves every visit's start this far back. */
  async function backdate(ms: number) {
    const visits = ((await session('tabVisits')) ?? {}) as TabVisits;
    const moved = Object.fromEntries(
      Object.entries(visits).map(([tab, visit]) => [tab, { ...visit, startedAt: visit.startedAt - ms }]),
    );
    await control.evaluate(
      (value) => (globalThis as unknown as { chrome: typeof browser }).chrome.storage.session.set({ tabVisits: value }),
      moved,
    );
  }

  /** Hides the tab and shows it again, so it asks for its visit and checks. */
  async function lookAgain(tab: Page) {
    await control.bringToFront();
    await tab.bringToFront();
  }

  const limitAllTheTime = (limit: SiteSettings['limit']) =>
    setStored(control, { siteSettings: [{ recipeId: 'reddit', limit }] });

  beforeAll(async () => {
    t = await launch();
    control = await controlPage(t);
  });
  afterAll(() => t?.close());

  describe('with no session running', () => {
    let tab: Page;

    beforeAll(async () => {
      await limitAllTheTime({ minutes: 1 });
      tab = await t.browser.newPage();
      await tab.goto(urls.reddit);
    });

    it("shows the limit in the popup's No session tab", async () => {
      const popup = await openPopup(t, tab);
      await expect
        .poll(() => text(popup))
        .toContain('Each visit to Reddit with no session running gets 1 min, then its tab locks.');
      await popup.close();
    });

    it('starts a visit and leaves the tab open', async () => {
      await expect
        .poll(async () => Object.values(((await session('tabVisits')) ?? {}) as TabVisits))
        .toEqual([{ recipeId: 'reddit', startedAt: expect.any(Number) }]);
      expect(await overlayText(tab)).toBeNull();
    });

    it('shows a quiet countdown in the last minute', async () => {
      await backdate(30_000);
      await lookAgain(tab);
      await expect.poll(() => clockText(tab)).toMatch(/Reddit · 0:[23]\d/);
      expect(await overlayText(tab)).toBeNull();
    });

    it('locks the tab once its minutes are up', async () => {
      await backdate(31_000);
      await lookAgain(tab);
      await expect.poll(() => overlayText(tab)).toContain('Your 1 min on Reddit are up');
      expect(await clockText(tab)).toBeNull();
    });

    it('stays locked when the tab reloads, the same visit', async () => {
      await tab.reload();
      await expect.poll(() => overlayText(tab)).toContain('Your 1 min on Reddit are up');
    });

    it('gives a new visit its own minutes after leaving the site', async () => {
      await tab.goto(urls.other);
      await tab.goto(urls.reddit);
      const fresh = async () =>
        Object.values(((await session('tabVisits')) ?? {}) as TabVisits).some(
          (visit) => Date.now() - visit.startedAt < 20_000,
        );
      await expect.poll(fresh).toBe(true);
      expect(await overlayText(tab)).toBeNull();
    });

    it('takes a break in every tab after a visit, with one set', async () => {
      await limitAllTheTime({ minutes: 1, breakMinutes: 5 });
      await backdate(61_000);
      await lookAgain(tab);
      await expect.poll(() => overlayText(tab)).toContain('Reddit is on a break');
      await expect
        .poll(async () => ((await session('siteBreaks')) as Record<string, number>)?.reddit)
        .toBeGreaterThan(Date.now() + 3 * 60_000);

      const other = await t.browser.newPage();
      await other.goto(urls.reddit);
      await expect.poll(() => overlayText(other)).toContain('Reddit is on a break');
      await other.close();
    });

    it('opens again when the limit is taken off', async () => {
      await setStored(control, { siteSettings: [] });
      await expect.poll(() => overlayText(tab)).toBeNull();
      await tab.close();
    });
  });

  describe('in a session', () => {
    beforeAll(async () => {
      await control.evaluate(() =>
        (globalThis as unknown as { chrome: typeof browser }).chrome.storage.session.set({ siteBreaks: {} }),
      );
      const profiles: Profile[] = starterProfiles.map((p) =>
        p.id === 'writing'
          ? { ...p, sites: p.sites.map((s) => (s.recipeId === 'reddit' ? { ...s, limit: { minutes: 2 } } : s)) }
          : p,
      );
      await setStored(control, { profiles, siteSettings: [{ recipeId: 'youtube', limit: { minutes: 1 } }] });
      await startSession(control, 'writing');
    });

    it("uses the profile's limit", async () => {
      const tab = await t.browser.newPage();
      await tab.goto(urls.reddit);
      await expect.poll(async () => Object.keys(((await session('tabVisits')) ?? {}) as TabVisits).length).toBe(1);
      await backdate(2 * 60_000);
      await lookAgain(tab);
      await expect.poll(() => overlayText(tab)).toContain('Your 2 min on Reddit are up');
      expect(await overlayText(tab)).toContain('Writing');
      await tab.close();
    });

    it("leaves out the site's own limit, which is for no session", async () => {
      const tab = await t.browser.newPage();
      await tab.goto(urls.youtube);
      await backdate(5 * 60_000);
      await lookAgain(tab);
      await new Promise((resolve) => setTimeout(resolve, 500));
      expect(await overlayText(tab)).toBeNull();
      await tab.close();
    });
  });
});
