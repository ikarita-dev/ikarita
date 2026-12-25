// Sends a person with no session to the login page.
import { NextResponse, type NextRequest } from "next/server";

export function proxy(request: NextRequest) {
  if (request.cookies.has("session")) return NextResponse.next();
  return NextResponse.redirect(new URL("/login", request.url));
}

export const config = { matcher: ["/bikes/:path*", "/customers/:path*", "/repairs/:path*", "/invoices/:path*"] };
