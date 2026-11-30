import { describe, expect, it } from 'vitest';
import { withSiteLimit } from './edits';
import { withAllTheTimeLimit } from './siteSettings';
import { sitesLooser } from './sites';
import type { Profile, Session, SiteRule, SiteSettings } from './types';
import { describeLimit, limitLooser, maxLimitMinutes, tidyLimit, visitLimitFor, visitState } from './visitLimit';

const min = 60_000;
const profile: Profile = {
  id: 'research',
  name: 'Research',
  sites: [
    {
      recipeId: 'reddit',
      level: 'tamed',
      limit: { minutes: 2 },
      paths: [
        { path: '/r/all', level: 'restricted' },
        { path: '/r/help', level: 'allowed' },
      ],
    },
    { recipeId: 'youtube', level: 'redirected', limit: { minutes: 5 } },
  ],
};
const session: Session = { id: 's', profileId: 'research', startedAt: 0 };
const settings: SiteSettings[] = [{ recipeId: 'reddit', limit: { minutes: 3, breakMinutes: 10 } }];
const limitFor = (s: Session | null, recipeId: string, path?: string) =>
  visitLimitFor({ session: s, profiles: [profile], siteSettings: settings, recipeId, path });

describe('visitLimitFor', () => {
  it("uses the session's profile while the page is allowed or tamed", () => {
    expect(limitFor(session, 'reddit', '/r/writing')).toEqual({ minutes: 2 });
    expect(limitFor(session, 'reddit', '/r/help')).toEqual({ minutes: 2 });
    expect(limitFor(session, 'reddit')).toEqual({ minutes: 2 });
  });

  it('has none for pages kept away already, or sites the profile has no limit on', () => {
    expect(limitFor(session, 'reddit', '/r/all')).toBeUndefined();
    expect(limitFor(session, 'youtube')).toBeUndefined();
    expect(limitFor(session, 'x')).toBeUndefined();
  });

  it("uses the site's own limit with no session running", () => {
    expect(limitFor(null, 'reddit')).toEqual({ minutes: 3, breakMinutes: 10 });
    expect(limitFor(null, 'youtube')).toBeUndefined();
  });
});

describe('visitState', () => {
  it('locks the tab once its minutes are up, with no break', () => {
    const limit = { minutes: 2 };
    expect(visitState(limit, { startedAt: 0 }, 1 * min)).toEqual({ state: 'open', endsAt: 2 * min });
    expect(visitState(limit, { startedAt: 0 }, 2 * min)).toEqual({ state: 'up' });
    expect(visitState(limit, { startedAt: 0 }, 90 * min)).toEqual({ state: 'up' });
  });

  it('takes a break after the minutes, then opens again, round and round', () => {
    const limit = { minutes: 2, breakMinutes: 10 };
    expect(visitState(limit, { startedAt: 0 }, 1 * min)).toEqual({ state: 'open', endsAt: 2 * min });
    expect(visitState(limit, { startedAt: 0 }, 2 * min)).toEqual({ state: 'break', until: 12 * min });
    expect(visitState(limit, { startedAt: 0 }, 12 * min)).toEqual({ state: 'open', endsAt: 14 * min });
    expect(visitState(limit, { startedAt: 0 }, 15 * min)).toEqual({ state: 'break', until: 24 * min });
  });

  it("locks every tab during the site's break, and starts a new visit's minutes after it", () => {
    const limit = { minutes: 2, breakMinutes: 10 };
    const visit = { startedAt: 5 * min, breakUntil: 12 * min };
    expect(visitState(limit, visit, 6 * min)).toEqual({ state: 'break', until: 12 * min });
    expect(visitState(limit, visit, 13 * min)).toEqual({ state: 'open', endsAt: 14 * min });
    // A break long over doesn't hold up a visit that started after it.
    expect(visitState(limit, { startedAt: 30 * min, breakUntil: 12 * min }, 31 * min)).toEqual({
      state: 'open',
      endsAt: 32 * min,
    });
  });

  it('ignores a break once breaks are turned off', () => {
    expect(visitState({ minutes: 2 }, { startedAt: 5 * min, breakUntil: 12 * min }, 6 * min)).toEqual({
      state: 'open',
      endsAt: 7 * min,
    });
  });
});

describe('tidyLimit', () => {
  it('drops a limit with no minutes and a break with none, and keeps both in range', () => {
    expect(tidyLimit({ minutes: 0, breakMinutes: 5 })).toBeUndefined();
    expect(tidyLimit(undefined)).toBeUndefined();
    expect(tidyLimit({ minutes: 2, breakMinutes: 0 })).toEqual({ minutes: 2 });
    expect(tidyLimit({ minutes: 2.4, breakMinutes: 9_000 })).toEqual({ minutes: 2, breakMinutes: maxLimitMinutes });
    expect(tidyLimit({ minutes: Number.NaN })).toBeUndefined();
  });
});

describe('describeLimit', () => {
  it('says what a limit does', () => {
    expect(describeLimit(undefined)).toBe('No time limit');
    expect(describeLimit({ minutes: 2 })).toBe('2 min a visit');
    expect(describeLimit({ minutes: 2, breakMinutes: 15 })).toBe('2 min a visit, then a 15 min break');
  });
});

describe('editing a limit', () => {
  it('sets and takes off a profile limit, adding the site at the level every other site has', () => {
    const set = withSiteLimit([profile], 'research', 'site:docs.com', { minutes: 5, breakMinutes: 0 });
    expect(set[0]!.sites.at(-1)).toEqual({ recipeId: 'site:docs.com', level: 'allowed', limit: { minutes: 5 } });
    const off = withSiteLimit(set, 'research', 'site:docs.com', undefined);
    expect(off[0]!.sites.at(-1)).toEqual({ recipeId: 'site:docs.com', level: 'allowed' });
  });

  it('sets a limit with no session running, and drops the site once nothing is left', () => {
    const set = withAllTheTimeLimit([], 'reddit', { minutes: 2 });
    expect(set).toEqual([{ recipeId: 'reddit', limit: { minutes: 2 } }]);
    expect(withAllTheTimeLimit(set, 'reddit', undefined)).toEqual([]);
  });
});

describe('a limit during a Hard session', () => {
  it('can only get stricter', () => {
    const before = { minutes: 2, breakMinutes: 15 };
    expect(limitLooser(undefined, { minutes: 2 })).toBe(false);
    expect(limitLooser(before, { minutes: 1, breakMinutes: 30 })).toBe(false);
    expect(limitLooser(before, undefined)).toBe(true);
    expect(limitLooser(before, { minutes: 3, breakMinutes: 15 })).toBe(true);
    expect(limitLooser(before, { minutes: 2 })).toBe(true);
  });

  it('counts in sitesLooser only while some of the site is open', () => {
    const limited: SiteRule = { recipeId: 'reddit', level: 'tamed', limit: { minutes: 2 } };
    const looser = (after: SiteRule) => sitesLooser({ sites: [limited] }, { sites: [after] });
    expect(looser({ recipeId: 'reddit', level: 'tamed' })).toBe(true);
    expect(looser({ recipeId: 'reddit', level: 'tamed', limit: { minutes: 1 } })).toBe(false);
    expect(looser({ recipeId: 'reddit', level: 'restricted' })).toBe(false);
    expect(looser({ recipeId: 'reddit', level: 'restricted', paths: [{ path: '/r/a', level: 'tamed' }] })).toBe(true);
  });
});
