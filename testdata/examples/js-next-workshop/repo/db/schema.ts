// The tables of the workshop.
import { boolean, integer, pgTable, serial, text, timestamp } from "drizzle-orm/pg-core";

export const customers = pgTable("customers", { id: serial("id").primaryKey(), name: text("name").notNull(), email: text("email").notNull() });
export const bikes = pgTable("bikes", { id: serial("id").primaryKey(), customer: integer("customer_id").notNull(), brand: text("brand").notNull() });
export const repairs = pgTable("repairs", { id: serial("id").primaryKey(), bike: integer("bike_id").notNull(), work: text("work").notNull(), status: text("status").notNull() });
export const invoices = pgTable("invoices", { id: serial("id").primaryKey(), repair: integer("repair_id").notNull(), cents: integer("cents").notNull(), paid: boolean("paid").notNull() });
export const mechanics = pgTable("mechanics", { id: serial("id").primaryKey(), email: text("email").notNull(), code: text("code") });
export const sessions = pgTable("sessions", { id: text("id").primaryKey(), mechanic: integer("mechanic_id").notNull(), end: timestamp("ends_at").notNull() });
