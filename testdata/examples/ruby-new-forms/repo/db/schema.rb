ActiveRecord::Schema[8.0].define(version: 2026_01_10_090000) do
  create_table "notes", force: :cascade do |t|
    t.string "title", null: false
  end
end
