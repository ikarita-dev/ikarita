module Tidy
  module Csv
    # Writes the clean rows.
    class Writer
      def write(path)
        Reader.new.rows(path)
      end
    end
  end
end
