// The frame of each page: the name of the workshop and the menu.
import type { ReactNode } from "react";

export default function Layout({ children }: { children: ReactNode }) {
  return (
    <html lang="en">
      <body>
        <nav><a href="/repairs">Repairs</a> <a href="/bikes">Bikes</a> <a href="/customers">Customers</a></nav>
        {children}
      </body>
    </html>
  );
}
