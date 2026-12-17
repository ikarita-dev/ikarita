import Script from "next/script";

export function Footer() {
  return (
    <footer>
      <a href="https://status.acme.dev">Status</a>
      <Script src="https://challenges.cloudflare.com/x.js" />
    </footer>
  );
}
