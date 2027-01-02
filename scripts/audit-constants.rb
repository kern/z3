#!/usr/bin/env ruby
# No magic constants in the engine or the kit: a number with a meaning has a
# name, or a quest supplies it. Numbers inside `const`, `static` and `type`
# items have one. 0, 1 and 2 may stand for themselves.
#
# Older files still have some. `constants-left.txt` says how many, and no file
# may have more than that; a file that is not listed there has none. After
# naming some, run this with --update.
ROOT = File.expand_path('..', __dir__)
LEFT = File.join(__dir__, 'constants-left.txt')
TEST_FILE = %r{/tests/|/examples/|_tests?/|tests?\.rs\z}
NUMBER = /(?<![\w.])(0x\h[\h_]*|\d[\d_]*(?:\.\d+)?)(?:_?[iuf]\d+|_?[iu]size)?(?!\w)/
PLAIN = [0, 1, 2].freeze

def without_tests(text)
  text.split(/^#\[cfg\(test\)\]\n(?:#\[[^\n]*\n)*mod /).first
end

# Comments and texts have no code in them.
def bare(text)
  text.gsub(%r{//[^\n]*}, '').gsub(/"(?:\\.|[^"\\])*"/m, '""').gsub(/b?'(?:\\.|[^'\\])'/, "' '")
end

# The code without what has a name.
def unnamed(text)
  rest = +''
  from = 0
  while (found = text.match(/\b(?:(?:const|static)\s+(?!fn\b|unsafe\b)\w+\s*:|type\s+\w+\s*=)/, from))
    rest << text[from...found.begin(0)]
    at = found.end(0)
    depth = 0
    until at >= text.size || (text[at] == ';' && depth.zero?)
      depth += 1 if '([{'.include?(text[at])
      depth -= 1 if ')]}'.include?(text[at])
      at += 1
    end
    from = at
  end
  rest << text[from..]
end

def count(path)
  code = unnamed(bare(without_tests(File.read(path))))
  code.scan(NUMBER).flatten.count { |word| !PLAIN.include?(word.start_with?('0x') ? word.hex : word.delete('_').to_f) }
end

files = Dir[File.join(ROOT, 'crates/{z3-engine,z3-kit}/src/**/*.rs')].sort.reject { |path| path.match?(TEST_FILE) }
found = files.to_h { |path| [path.delete_prefix("#{ROOT}/"), count(path)] }.reject { |_, number| number.zero? }
if ARGV.include?('--update')
  File.write(LEFT, found.map { |path, number| "#{number} #{path}\n" }.join)
end
allowed = File.readlines(LEFT, chomp: true).to_h { |line| line.split(' ', 2).reverse }.transform_values(&:to_i)
worse = found.select { |path, number| number > allowed.fetch(path, 0) }
unless worse.empty?
  warn 'Magic constants, which need a name:'
  worse.each { |path, number| warn "  #{path}: #{number}, and #{allowed.fetch(path, 0)} are allowed" }
  exit 1
end
puts "constants: #{found.values.sum} without a name are left, in #{found.size} files"
