class CreateParts < ActiveRecord::Migration[8.0]
  def change
    create_table :parts do |t|
      t.string :name, null: false, index: { unique: true }
      t.integer :price_cents, null: false
      t.integer :in_stock, null: false, default: 0

      t.timestamps
    end

    create_table :fitted_parts do |t|
      t.references :repair, null: false, foreign_key: true
      t.references :part, null: false, foreign_key: true
      t.integer :quantity, null: false, default: 1

      t.timestamps
    end
  end
end
