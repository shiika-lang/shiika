# Expressions

## Comments

A comment starts with `#` and continues to the end of the line.

```sk
# This is a comment
p 1  # This is a comment too
```

## Literals

- `1` evaluates to an instance of `Int`
- `1.0` evaluates to an instance of `Float`
- `"foo"` evaluates to an instance of `String`
  (`#{}` embeds the value of an expression; see
  [Basic Types](./basic_types.md#interpolation))
- `true` and `false` evaluates to an instance of `Bool`

### Array literal

- `[1, 2]` evaluates to an instance of `Array<Int>`
- `[1, "foo"]` evaluates to an instance of `Array<Object>`

## Self expression

Example

```sk
class A
  def foo
    self  #=> The type of `self` is `A` here
    self.bar
  end

  def bar
    puts "bar"
  end
end
```

In the toplevel, `self` evaluates to the toplevel self. The type of toplevel self is `Object`.

## Variable declaration/assignment

There are two ways to declare a local variable.

- `let x = 1`
- `var x = 1`

Reassigning to `x` only allowed for the latter form.

- `let @a = 1`
- `var @a = 1`

### Type annotation

The type of a variable is inferred from the initial value. You can also give it explicitly:

- `var x: Maybe<Int> = None`
- `var @a: Maybe<Int> = None`

The initial value must conform to the annotated type. The type of an annotated local variable is fixed; reassigning a value which does not conform to it is an error. (A local variable without annotation gets widened instead; eg. `var x = None; x = Some.new(1)` is allowed.)

## Lambda expression

An instance of the classes `Fn0`, `Fn1`, ..., `Fn9` is called a _lambda_. Lambdas can be created by _lambda expression_.

- `fn{ p 1 }` evaluates to an instance of `Fn0<Void>`
- `fn(x: Int){ p x }` evaluates to an instance of `Fn1<Int, Void>`

### Invoking a function

```sk
f = fn{ p 1 }
f()
```

Note that you need to assign it to a variable to invoke it. You cannot do this:

```sk
# NG
(fn{ p 1 })()
```

## Method call

- `1.abs`
- `foo`
- `foo()`
- `foo(1, 2, 3)`

### Blocks

- `foo(1, 2, 3){|x: Int| p x}`
- `foo(1, 2, 3) do |x: Int| p x end`

These are mostly equal to

- `foo(1, 2, 3, fn(x: Int){ p x })`

but some behaviors, `break` and `return` for example, are different between _fn_ (a lambda made by lambda expression) and _block_ (a lambda made by `{}` or `do...end` on a method call).

Conventionally, `do...end` is used when the value of the block is not used.

Type annotations are mandatory now but it should be inferred in the future version of Shiika.

## Logical operators

The type of these expressions are `Bool`.

- `!x`
- `x and y`
- `x or y`

Both `x` and `y` must be `Bool`.

Note for Rubyists: Instead of having both `&&/||` and `and/or`, Shiika only has the latter and its precedence is the same as Ruby's `&&/||`. In short, just use `and/or` as Ruby's `&&/||`.

## Conditional expression

### If

Example

```sk
if foo
  puts "foo"
elsif bar
  puts "bar
else
  puts "otherwise"
end

x = if a then b else c end
```

The type of an if condition (`foo`, `bar` and `a` avobe) must be `Bool`.

The types of if branches must be the same, except `Void` (such as `puts`) and `Never` (`break` or `return`).

### If modifier

`x if y` is equivalent to

```sk
if y
  x
end
```

### Unless

```sk
unless foo
  puts "otherwise"
end
```

is equivalent to

```sk
if !foo
  puts "otherwise"
end
```

Note: `unless` cannot take `elsif` or `else` clause.

### Unless modifier

`x unless y` is equivalent to

```sk
if !y
  x
end
```

### Conditional operator

`a ? b : c` is equivalent to

```sk
if a
  b
else
  c
end
```

## Match expression

`match` compares a value against patterns. See
[Pattern Matching](./pattern_matching.md).

```sk
match a
when Some(n)
  p n
when None
  p "none."
end
```

## Loop and jump expressions

### While

```sk
var a = 1
while a < 10
  p a
  a += 1
end
```

Type of a while expressions is `Void`.

### Break

`break` escapes from the current loop (a `while` or a block), or from the
current fn with a value (`break x`).

```sk
var a = 1
while a < 10
  p a
  break if a == 5   #=> cannot take a value
  a += 1
end

[1, 2, 3].each do |i: Int|
  p i
  break if i == 2   #=> cannot take a value
end

let f = fn(){
  break 1 if foo    #=> escapes from the fn, returning 1
  2
}
```

### Return

`return` escapes from the current method.

You cannot use `return` inside a fn; use `break` to escape from a fn instead.

```sk
f = fn(){ return }  #=> error
g = fn(){
  break 1 if foo    #=> ok
  2
}
```

(NOTE: non-local return is not yet implemented - see #242)
