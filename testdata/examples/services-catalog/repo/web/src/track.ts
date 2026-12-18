// Counts the visits of the shop.
import posthog from "posthog-js";

posthog.init(import.meta.env.VITE_POSTHOG_KEY);

export function track(event: string): void {
  posthog.capture(event);
}
