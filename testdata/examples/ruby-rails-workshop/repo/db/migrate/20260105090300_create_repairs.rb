class CreateRepairs < ActiveRecord::Migration[8.0]
  def change
    create_table :repairs do |t|
      t.references :bike, null: false, foreign_key: true
      t.references :mechanic, null: false, foreign_key: true
      t.text :work, null: false
      t.decimal :hours, precision: 5, scale: 2, null: false, default: 0
      t.date :due_on, null: false
      t.datetime :finished_at
      t.datetime :collected_at

      t.timestamps
    end
  end
end
