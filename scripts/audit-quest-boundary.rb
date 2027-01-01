#!/usr/bin/env ruby
# Keeps three things apart: the engine, the quests that run on it, and the
# original console with its memory, which only the parity side knows.
# docs/quest-engine-boundary.md explains the rules and lists what was moved.
require 'open3'

ROOT = File.expand_path('..', __dir__)
CLEAN = %w[z3-engine z3-play z3-kit z3-game z3-demo z3-quests z3-window].freeze
TEST_FILE = %r{/tests/|/examples/|_tests?/|tests?\.rs\z|frozen|original_(?:image|access)\.rs\z}

# Words of the console's hardware.
HARDWARE = /(?<![a-z])(?:wram|vram|sram|cgram|oam|hdma|dma|nmi|ppu|apu|spc|snes|mode7|m7[a-dxy]|inidisp|[bw]g?[1-4][hv]ofs|7[ef]_?[0-9a-f]{4})(?![a-z])/i
# Ways to reach state by the original's address.
BY_ADDRESS = /Field::original\(|\.address\(\)|\b(?:to_image|from_image(?:_for)?|load_image|legacy_(?:read|write)\w*|copy_legacy_\w+|read_[ui](?:8|16|32)\(0x|write_[ui](?:8|16|32)\(0x)/
# Names that belong to one adventure.
STORY = /agahnim|ganon(?!dorf_)|sahasrahla|kakariko|hyrule|triforce|\bkiki\b|\bzora|hobo|locksmith|thieves|lumberjack|death_?mountain|misery|desert_palace|tagalong_[A-Z]/i

def abort_with(title, rows)
  rows = rows.uniq
  warn "#{title}:"
  rows.first((ENV["ROWS"] || 40).to_i).each { |row| warn "  #{row}" }
  exit 1
end

# Source without the items under #[cfg(test)], as pairs of line number and text.
def production(path)
  closing = nil
  File.readlines(path).each_with_index.map do |line, index|
    if closing.nil? && (match = line.match(/\A(\s*)#\[cfg\(test\)\]/))
      closing = /\A#{match[1]}(?:\}|(?!#\[|\/\/)\S.*;$)/
      next
    end
    if closing
      closing = nil if line.match?(closing)
      next
    end
    [index + 1, line]
  end.compact
end

def scan(crates, pattern)
  crates.flat_map do |crate|
    Dir[File.join(ROOT, 'crates', crate, 'src/**/*.rs')].sort.reject { |f| f.match?(TEST_FILE) }.flat_map do |file|
      production(file).map do |number, line|
        text = line.gsub(%r{(?:c/)?src/\w+\.[ch]|z3_console::[\w:]+|saves/sram\.dat|"\h{20,}}, '')
        "#{file.delete_prefix("#{ROOT}/")}:#{number}: #{line.strip}" if text.match?(pattern)
      end.compact
    end
  end
end

def self_test
  raise 'hardware pattern is blind' unless ['oam_x', 'VRAM_WORDS', 'BYTE_7E0FC6', 'scratch_hdma'].all? { |s| s.match?(HARDWARE) }
  raise 'hardware pattern is too wide' if ['roam', 'landmark', 'geldman', 'display'].any? { |s| s.match?(HARDWARE) }
  raise 'address pattern is blind' unless 'memory.legacy_read(4)'.match?(BY_ADDRESS)
end

self_test
{
  'Hardware words in the engine or a quest' => [CLEAN, HARDWARE],
  'State reached by address in the engine or a quest' => [CLEAN, BY_ADDRESS],
  'Story names in the engine' => [%w[z3-engine], STORY]
}.each do |title, (crates, pattern)|
  found = scan(crates, pattern)
  abort_with(title, found) unless found.empty?
end
puts 'Engine and quests: no hardware words, no access by address; engine: no story names'

# Dependencies point one way.
{
  'z3-engine' => %w[z3-core],
  'z3-mapping' => %w[z3-core z3-engine],
  'z3-console' => %w[z3-core z3-engine z3-mapping z3-opus z3-snes z3-synth],
  'z3-synth' => %w[],
  'z3-play' => %w[z3-core z3-engine z3-synth],
  'z3-game' => %w[z3-core z3-engine z3-kit],
  'z3-kit' => %w[png z3-core z3-engine z3-play],
  'z3-demo' => %w[z3-core z3-engine z3-kit z3-play],
  'z3-quests' => %w[z3-core z3-demo z3-engine z3-kit z3-play],
  'z3-window' => %w[z3-core z3-engine z3-game z3-kit z3-play z3-quests z3-sdl z3-synth serde toml]
}.each do |crate, allowed|
  manifest = File.read(File.join(ROOT, "crates/#{crate}/Cargo.toml"))
  section = manifest[/^\[dependencies\]\n(.*?)(?=^\[|\z)/m, 1].to_s
  extra = section.scan(/^([\w-]+) *=/).flatten - allowed
  abort_with("#{crate} may not depend on", extra) unless extra.empty?
  abort_with("#{crate} turns on the parity features", [section]) if !%w[z3-mapping z3-console].include?(crate) && section.match?(/layout|test-support/)
end
puts 'Dependencies: quest -> player -> engine; only the console and the comparison know the mapping'

# Every field of the mapping pairs with a C variable at the same address.
variables = Hash.new { |hash, key| hash[key] = [] }
%w[c/src/variables.h c/src/features.h].each do |path|
  File.foreach(File.join(ROOT, path)) do |line|
    match = line.match(/^#define (\w+)\b.*g_ram\s*\+\s*(0x\h+|\d+)/)
    variables[Integer(match[2])] << match[1].downcase if match
  end
end
places = File.read(File.join(ROOT, 'crates/z3-mapping/src/places.rs'))
unnamed = 0
wrong = places.scan(/^ {4}(\w+) = (0x\h+), 0x\h+;(?: \/\/ (\w+))?$/).map do |name, address, c_name|
  known = variables[address.hex]
  if known.empty?
    unnamed += 1
    next "#{name} has no C variable at #{address} but claims #{c_name}" if c_name
  elsif !known.include?((c_name || name).downcase)
    "#{name} at #{address}: C has #{known.join(', ')}"
  end
end.compact
abort_with('Places that do not match c/src/variables.h', wrong) unless wrong.empty?
puts "Places: every one pairs with its C variable (#{unnamed} are free bytes in C)"

# Every decision a quest makes is compared with C by z3-verify's check_rules.
trait = File.read(File.join(ROOT, 'crates/z3-engine/src/quest.rs'))[/^pub trait Quest: .*?^}/m]
decisions = trait.scan(/^    fn (\w+)/).flatten
checked = File.read(File.join(ROOT, 'crates/z3-verify/src/rule_probe/rules.rs')).scan(/^    (?:pure|live|acts) (\w+)\(/).flatten
# Not decisions about play: what the quest is called and what it saves. The
# rest is what the original does not have at all: worlds with other rules, lands
# with their pits and solid characters, and numbers of more than two bytes. With their defaults nothing changes, so the
# original adventure must not answer them.
wide = %w[in_world limits character_health hit_strength land land_outside on_tile_worked
          pit_damage is_solid gait]
other = %w[name new_state chapter_save] + wide
answered = scan(%w[z3-game], /^\s*fn (?:#{wide.join('|')})\(/)
abort_with('The original adventure answers questions that C does not have', answered) unless answered.empty?
unchecked = decisions - checked - other
abort_with('Quest rules that are not compared with C', unchecked) unless unchecked.empty?
gone = checked - decisions
abort_with('Compared rules that are gone', gone) unless gone.empty?
puts "Rules: all #{checked.size} decisions of a quest are compared with C"

# The compiler is the real proof: these builds have no access by address. The
# demo's tests play whole quests without the parity layer.
{ 'z3-engine' => [], 'z3-play' => [], 'z3-kit' => [], 'z3-game' => [], 'z3-demo' => %w[--all-targets] }.each do |crate, options|
  output, status = Open3.capture2e('cargo', 'check', '-q', '-p', crate, *options, chdir: ROOT)
  abort_with("#{crate} does not build on its own", output.lines) unless status.success?
end
puts 'Engine, player and quests build without access by address and without the parity layer'
