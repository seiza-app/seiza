import { levelFor } from './paths';
import { sessionProfile } from './profiles';
import { siteSettingsFor } from './siteSettings';
import type { Profile, Session, SiteSettings, VisitLimit } from './types';

// A time limit on each visit to a site that's allowed or tamed (Rust: VisitLimit in sites.rs).
// A tab gets its minutes on the site, then locks. With a break, the whole site then stays locked
// in every tab for the break, and opens again after it. Without one, only that tab locks, and the
// next visit (leaving the site and coming back, or another tab) gets its own minutes.
//
// In a session the profile's limit applies, like its taming. With no session running, the
// site's own limit does (SiteSettings), like taming all the time.

/** The longest a visit or a break can be. The desktop app keeps the same (sites.rs). */
export const maxLimitMinutes = 240;

/** Visit lengths and breaks offered, in minutes. A saved one that isn't here (from a backup, say) is shown too. */
export const limitMinuteChoices = [1, 2, 5, 10, 15] as const;
export const breakMinuteChoices = [5, 15, 30, 60] as const;

/** A limit as it can be kept: none for no minutes, no break for no break minutes, and none past the most. */
export function tidyLimit(limit: VisitLimit | undefined): VisitLimit | undefined {
  const minutes = whole(limit?.minutes);
  if (!limit || !minutes) return undefined;
  const breakMinutes = whole(limit.breakMinutes);
  return breakMinutes ? { minutes, breakMinutes } : { minutes };
}

function whole(minutes: number | undefined): number {
  return Number.isFinite(minutes) && minutes! > 0 ? Math.min(maxLimitMinutes, Math.round(minutes!)) : 0;
}

/**
 * The time limit on a page right now: the session's profile's, while the page is allowed or
 * tamed, or with no session running, the site's own. Redirected and restricted pages have none;
 * they're kept away already.
 */
export function visitLimitFor(options: {
  session: Session | null;
  profiles: readonly Profile[];
  siteSettings: readonly SiteSettings[];
  recipeId: string;
  path?: string;
}): VisitLimit | undefined {
  const { session, profiles, siteSettings, recipeId, path } = options;
  if (!session) return tidyLimit(siteSettingsFor(siteSettings, recipeId)?.limit);
  const profile = sessionProfile(profiles, session);
  const level = levelFor(profile, recipeId, path);
  if (level !== 'allowed' && level !== 'tamed') return undefined;
  return tidyLimit(profile?.sites.find((site) => site.recipeId === recipeId)?.limit);
}

/** One tab's visit to a site, and the site's break, if it's had one. */
export interface Visit {
  /** When the tab came to the site. */
  startedAt: number;
  /** When the site's latest break ends, from any tab. */
  breakUntil?: number;
}

export type VisitState =
  /** Still open, until `endsAt`. */
  | { state: 'open'; endsAt: number }
  /** Locked for a break, in every tab, until `until`. Then it opens again. */
  | { state: 'break'; until: number }
  /** This visit's minutes are up, and there's no break: the tab stays locked. */
  | { state: 'up' };

/**
 * Where a visit stands. A visit's minutes start when it began or when the site's last break
 * ended, whichever is later. With a break, a tab left on the site goes round: its minutes, then
 * the break, then its minutes again.
 */
export function visitState(limit: VisitLimit, visit: Visit, now: number): VisitState {
  const open = limit.minutes * 60_000;
  const rest = (limit.breakMinutes ?? 0) * 60_000;
  // A break that's been turned off since doesn't count.
  const breakUntil = rest ? (visit.breakUntil ?? 0) : 0;
  if (breakUntil > now) return { state: 'break', until: breakUntil };

  const start = Math.max(visit.startedAt, breakUntil);
  const elapsed = Math.max(0, now - start);
  if (!rest) return elapsed < open ? { state: 'open', endsAt: start + open } : { state: 'up' };

  const round = start + Math.floor(elapsed / (open + rest)) * (open + rest);
  return now < round + open ? { state: 'open', endsAt: round + open } : { state: 'break', until: round + open + rest };
}

/** "2 min a visit", or "2 min a visit, then a 15 min break", for showing a limit. */
export function describeLimit(limit: VisitLimit | undefined): string {
  if (!limit) return 'No time limit';
  const visit = `${limit.minutes} min a visit`;
  return limit.breakMinutes ? `${visit}, then a ${limit.breakMinutes} min break` : visit;
}

/**
 * Whether `after` gives a visit more than `before` did: no limit where there was one, more
 * minutes, or a shorter break (or none). Not allowed during a Hard session.
 */
export function limitLooser(before: VisitLimit | undefined, after: VisitLimit | undefined): boolean {
  if (!before) return false;
  if (!after) return true;
  return after.minutes > before.minutes || (after.breakMinutes ?? 0) < (before.breakMinutes ?? 0);
}
