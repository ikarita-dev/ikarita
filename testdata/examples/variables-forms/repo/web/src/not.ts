// The forms that do not count.
const key = "STRIPE_NOT_FIXED";
export const a = process.env[key];
export const b = Deno.env.get(key);
export function read(env: Record<string, string>): string | undefined {
  return env.stripe_lower;
}
export const text = "process.env.STRIPE_IN_TEXT";
