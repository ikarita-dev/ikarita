import { integer, pgTable, serial, text } from "drizzle-orm/pg-core";
export const bikes = pgTable("bikes", { id: serial().primaryKey(), name: text().notNull(), price: integer().notNull() });
export const repairs = pgTable("repairs", { id: serial().primaryKey(), work: text().notNull(), state: text().notNull() });
