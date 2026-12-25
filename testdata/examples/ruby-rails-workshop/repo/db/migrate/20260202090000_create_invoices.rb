class CreateInvoices < ActiveRecord::Migration[8.0]
  def change
    create_table :invoices do |t|
      t.references :repair, null: false, foreign_key: true, index: { unique: true }
      t.integer :total_cents, null: false
      t.string :checkout_id
      t.datetime :paid_at

      t.timestamps
    end
  end
end
