# This file is auto-generated from the current state of the database. Instead
# of editing this file, please use the migrations feature of Active Record to
# incrementally modify your database, and then regenerate this schema definition.

ActiveRecord::Schema[8.0].define(version: 2026_02_02_090000) do
  # These are extensions that must be enabled in order to support this database
  enable_extension "pg_catalog.plpgsql"

  create_table "bikes", force: :cascade do |t|
    t.bigint "customer_id", null: false
    t.string "brand", null: false
    t.string "model"
    t.string "frame_number", null: false
    t.datetime "created_at", null: false
    t.datetime "updated_at", null: false
    t.index ["customer_id"], name: "index_bikes_on_customer_id"
    t.index ["frame_number"], name: "index_bikes_on_frame_number", unique: true
  end

  create_table "customers", force: :cascade do |t|
    t.string "name", null: false
    t.string "email", null: false
    t.string "phone"
    t.datetime "created_at", null: false
    t.datetime "updated_at", null: false
    t.index ["email"], name: "index_customers_on_email", unique: true
  end

  create_table "fitted_parts", force: :cascade do |t|
    t.bigint "repair_id", null: false
    t.bigint "part_id", null: false
    t.integer "quantity", default: 1, null: false
    t.datetime "created_at", null: false
    t.datetime "updated_at", null: false
    t.index ["part_id"], name: "index_fitted_parts_on_part_id"
    t.index ["repair_id"], name: "index_fitted_parts_on_repair_id"
  end

  create_table "invoices", force: :cascade do |t|
    t.bigint "repair_id", null: false
    t.integer "total_cents", null: false
    t.string "checkout_id"
    t.datetime "paid_at"
    t.datetime "created_at", null: false
    t.datetime "updated_at", null: false
    t.index ["repair_id"], name: "index_invoices_on_repair_id", unique: true
  end

  create_table "mechanics", force: :cascade do |t|
    t.string "name", null: false
    t.string "email", null: false
    t.string "password_digest", null: false
    t.datetime "created_at", null: false
    t.datetime "updated_at", null: false
    t.index ["email"], name: "index_mechanics_on_email", unique: true
  end

  create_table "parts", force: :cascade do |t|
    t.string "name", null: false
    t.integer "price_cents", null: false
    t.integer "in_stock", default: 0, null: false
    t.datetime "created_at", null: false
    t.datetime "updated_at", null: false
    t.index ["name"], name: "index_parts_on_name", unique: true
  end

  create_table "repairs", force: :cascade do |t|
    t.bigint "bike_id", null: false
    t.bigint "mechanic_id", null: false
    t.text "work", null: false
    t.decimal "hours", precision: 5, scale: 2, default: "0.0", null: false
    t.date "due_on", null: false
    t.datetime "finished_at"
    t.datetime "collected_at"
    t.datetime "created_at", null: false
    t.datetime "updated_at", null: false
    t.index ["bike_id"], name: "index_repairs_on_bike_id"
    t.index ["mechanic_id"], name: "index_repairs_on_mechanic_id"
  end

  add_foreign_key "bikes", "customers"
  add_foreign_key "fitted_parts", "parts"
  add_foreign_key "fitted_parts", "repairs"
  add_foreign_key "invoices", "repairs"
  add_foreign_key "repairs", "bikes"
  add_foreign_key "repairs", "mechanics"
end
