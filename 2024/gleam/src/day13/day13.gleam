import aoc
import gleam/float
import gleam/int
import gleam/io
import gleam/list
import gleam/option.{Some}
import gleam/regexp
import gleam/yielder.{type Yielder}
import vec2.{type Vec2}

type Button {
  Button(inc: Vec2, cost: Int)
}

type Machine {
  Machine(a: Button, b: Button, prize: Vec2)
}

type Input {
  Input(a_presses: Int, b_presses: Int, position: Vec2, cost: Int)
}

pub fn solution_part1(rows: List(String)) {
  let assert Ok(button_pattern) =
    regexp.from_string("Button .: X\\+(\\d+), Y\\+(\\d+)")

  let assert Ok(machine_pattern) =
    regexp.from_string("Prize: X\\=(\\d+), Y\\=(\\d+)")

  let machines =
    rows
    |> list.sized_chunk(3)
    |> list.map(parse_machine(_, machine_pattern, button_pattern))

  machines
  |> list.map(with_inputs(_, button_presses))
  |> list.map(fn(pair) {
    let #(machine, inputs) = pair

    let solution =
      inputs
      |> yielder.filter(fn(input: Input) { input.position == machine.prize })
      |> yielder.to_list

    case solution {
      [] -> 0
      [solution] -> solution.cost
      _ -> panic
    }
  })
  |> list.reduce(int.add)
  |> aoc.or_panic
}

pub fn solution_part2(rows: List(String)) {
  let assert Ok(button_pattern) =
    regexp.from_string("Button .: X\\+(\\d+), Y\\+(\\d+)")

  let assert Ok(machine_pattern) =
    regexp.from_string("Prize: X\\=(\\d+), Y\\=(\\d+)")

  let machines =
    rows
    |> list.sized_chunk(3)
    |> list.map(parse_machine(_, machine_pattern, button_pattern))

  machines
  // |> list.take(1)
  |> list.map(solve_machine)
  |> io.debug

  Nil
}

fn parse_machine(rows, machine_pattern, button_pattern) -> Machine {
  let assert [a, b, prize] = rows
  let a = parse_x_y_pattern(a, button_pattern)
  let b = parse_x_y_pattern(b, button_pattern)
  let prize = parse_x_y_pattern(prize, machine_pattern)

  Machine(a: Button(inc: a, cost: 3), b: Button(inc: b, cost: 1), prize:)
}

fn parse_x_y_pattern(line: String, pattern) -> Vec2 {
  let assert [match] = regexp.scan(pattern, line)
  let assert [Some(x), Some(y)] = match.submatches

  let assert Ok(x) = int.parse(x)
  let assert Ok(y) = int.parse(y)

  vec2.new(x, y)
}

fn button_presses(a: Button, b: Button) -> Yielder(Input) {
  let max = 100
  let a_presses = yielder.range(0, max)
  let b_presses = yielder.range(max, 0)

  permutations(a_presses, b_presses)
  |> yielder.map(fn(pair) {
    let #(a_presses, b_presses) = pair
    compute_input(a, b, a_presses, b_presses)
  })
}

fn compute_input(a: Button, b: Button, a_presses: Int, b_presses: Int) -> Input {
  let position =
    vec2.new(
      { a.inc.x * a_presses } + { b.inc.x * b_presses },
      { a.inc.y * a_presses } + { b.inc.y * b_presses },
    )
  let cost = { a.cost * a_presses } + { b.cost * b_presses }

  Input(a_presses:, b_presses:, position:, cost:)
}

fn with_inputs(machine: Machine, button_presses) -> #(Machine, Yielder(Input)) {
  #(machine, button_presses(machine.a, machine.b))
}

fn permutations(a: Yielder(a), b: Yielder(b)) -> Yielder(#(a, b)) {
  a |> yielder.flat_map(fn(x) { b |> yielder.map(fn(y) { #(x, y) }) })
}

pub fn gcd(a: Int, b: Int) -> Int {
  case b {
    0 -> a
    _ -> gcd(b, a % b)
  }
}

pub fn extended_gcd(a: Int, b: Int) -> #(Int, Int, Int) {
  case b {
    0 -> #(a, 1, 0)
    _ -> {
      let #(g, x1, y1) = extended_gcd(b, a % b)
      let x = y1
      let y = x1 - { a / b } * y1
      #(g, x, y)
    }
  }
}

fn solve_machine(machine: Machine) -> Result(Int, Nil) {
  let a_x = machine.a.inc.x |> int.to_float
  let a_y = machine.a.inc.y |> int.to_float
  let b_x = machine.b.inc.x |> int.to_float
  let b_y = machine.b.inc.y |> int.to_float
  let p_x = machine.prize.x |> int.to_float
  let p_y = machine.prize.y |> int.to_float

  let a =
    { p_y -. { { b_y *. p_x } /. b_x } } /. { a_y -. { { b_y *. a_x } /. b_x } }
  let b = { p_x -. a_x *. a } /. b_x

  let a = a |> float.round()
  let b = b |> float.round()

  case
    machine.prize.x == machine.a.inc.x * a + machine.b.inc.x * b
    && machine.prize.y == machine.a.inc.y * a + machine.b.inc.y * b
  {
    True -> {
      Ok(3 * a + b)
    }
    False -> Error(Nil)
  }
}
