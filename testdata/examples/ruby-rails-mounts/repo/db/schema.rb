ActiveRecord::Schema[8.0].define(version: 2026_02_01_090000) do
  create_table "concerts", force: :cascade do |t|
    t.string "title"
  end

  create_table "singers", force: :cascade do |t|
    t.string "name"
  end
end
