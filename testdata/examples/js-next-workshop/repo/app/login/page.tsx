"use client";

// The login of a mechanic.
import { useActionState } from "react";
import { login } from "./actions";

export default function Login() {
  const [error, action] = useActionState(login, null);
  return <form action={action}><input name="email" /><input name="code" /><button>Log in</button>{error}</form>;
}
