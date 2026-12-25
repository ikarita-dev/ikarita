class CreateBikes < ActiveRecord::Migration[8.0]
  def change
    create_table :bikes do |t|
      t.references :customer, null: false, foreign_key: true
      t.string :brand, null: false
      t.string :model
      t.string :frame_number, null: false, index: { unique: true }

      t.timestamps
    end
  end
end
