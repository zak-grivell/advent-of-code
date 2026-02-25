defmodule GridPrinter do
  def print_grid(points) do
    xs = Enum.map(points, fn {x, _y} -> x end)
    ys = Enum.map(points, fn {_x, y} -> y end)

    min_x = Enum.min(xs)
    max_x = Enum.max(xs)
    min_y = Enum.min(ys)
    max_y = Enum.max(ys)

    for y <- min_y..max_y do
      row =
        for x <- min_x..max_x do
          if MapSet.member?(points, {x, y}), do: "#", else: "."
        end
        |> Enum.join()
    end
  end
end


defmodule Solution do
  use Application

  def calculate_area({{x1,y1}, {x2,y2}}) do
    (abs(x2 - x1) + 1) * (abs(y2 - y1) + 1)
  end
  
  def parseInput(str) do
    String.split(str, "\n", trim: true)
    |> Enum.map(fn line ->
      String.split(line, ",")
      |> Enum.map(&String.to_integer/1)
      |> List.to_tuple()      
    end)
  end
  
  def partA(path) do
    nodes = File.read!(path)
    |> parseInput()

    nodes
    |> Enum.with_index()
    |> Enum.flat_map(fn {x, i} -> Enum.zip(Stream.cycle([x]), Enum.slice(nodes, i+1..length(nodes))) end)
    |> Enum.map(fn {{x1, y1}, {x2,y2}} ->  end)
    |> Enum.max()
  end

  def flood_fill(mp, {x,y}) do
    case MapSet.member?(mp, {x,y}) do
      true -> mp
      false ->
        next_map = MapSet.put(mp, {x,y})
        [{1,0}, {-1,0}, {0, -1}, {0,1}]
        |> Enum.reduce(next_map, fn {dx, dy}, mp ->
          flood_fill(mp, {dx+x, dy+y})
        end)
    end
  end

  def sign(x) do
    cond do
      x < 0 -> -1
      x > 0 -> 1
      x == 0 -> 0
    end
  end

  def v_add({x1,y1}, {x2,y2}) do
    {x1+x2, y1+y2}
  end
  def v_sub({x1,y1}, {x2,y2}) do
    {x1-x2, y1-y2}
  end

  def partB(path) do
    nodes = File.read!(path)
    |> parseInput()

    [start | middle] = nodes

    points = [start] ++ middle ++ [start]
    |> Enum.chunk_every(2,1, :discard)
    |> IO.inspect()
    |> Enum.flat_map(fn [{x1, y1}, {x2,y2}] ->
      case x1 - x2 do
        0 -> Enum.zip(Stream.cycle([x1]), y1..y2)
        _ -> Enum.zip(x1..x2, Stream.cycle([y1]))
      end
    end)
    |> IO.inspect()
    |> MapSet.new()

    [a,b,c | rest] = nodes

    IO.inspect([a,b,c])

    {x1, y1} = v_sub(a, b)
    {x2, y2} = v_sub(c, b)

    IO.inspect({x1, y1})
    IO.inspect({x2, y2})

    {bx,by} = b

    p = {sign(x1) + sign(x2) + bx, sign(y1) + sign(y2) + by }

    IO.inspect(p)
        
    # GridPrinter.print_grid(points)

    IO.puts("flood")
    points = flood_fill(points, p)
    IO.puts("flood_done")
    
    nodes
    |> Enum.with_index()
    |> Enum.flat_map(fn {x, i} -> Enum.zip(Stream.cycle([x]), Enum.slice(nodes, i+1..length(nodes))) end)
    |> Enum.sort_by(&calculate_area(&1), :desc)
    |> Enum.find(fn {{x1, y1},{x2, y2}} ->
      Enum.all?(x1..x2, & {&1, y1} in points) and
      Enum.all?(x1..x2, & {&1, y2} in points) and
      Enum.all?(y1..y2, & {x1, &1} in points) and
      Enum.all?(y1..y2, & {x2, &1} in points)
    end)
    |> IO.inspect()
    |> calculate_area()
  end

  @impl true
  def start(_type, _args) do
    # IO.puts("Part A: #{partA("input.txt")}")
    IO.puts("Part B: #{partB("input.txt")}")
    {:ok, self()}
  end
end
