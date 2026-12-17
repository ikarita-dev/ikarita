// The forms of the env object of a Worker.
export function read(env: Record<string, string>, c: { env: Record<string, string> }): string[] {
  return [env.STRIPE_WORKER_ENV, c.env.STRIPE_WORKER_MEMBER];
}

export class Handler {
  env: Record<string, string> = {};
  read(): string | undefined {
    return this.env.STRIPE_WORKER_THIS;
  }
}
