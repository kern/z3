# Replaces the field names in Rust source by the original's addresses, so the
# audits can compare them with c/src/variables.h. The table of addresses is the
# only place that pairs the two.
module FieldTable
  ROOT = File.expand_path('..', __dir__)
  FILES = %w[crates/z3-verify/src/mapping/places.rs].freeze

  def self.addresses
    @addresses ||= FILES.flat_map do |path|
      File.read(File.join(ROOT, path)).scan(/^\s+(\w+) = (0x[0-9a-f]+), 0x[0-9a-f]+;/)
    end.to_h.transform_values(&:hex)
  end

  def self.resolve(source)
    source.gsub(/\bat::([A-Z]\w*)(?:\.at\((0x\h+)\)| \+ (0x\h+))?/) do
      base = addresses.fetch(Regexp.last_match(1))
      format('0x%x', base + (Regexp.last_match(2) || Regexp.last_match(3) || '0').hex)
    end
  end
end
