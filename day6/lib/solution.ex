defmodule Solution do
  use Application

  def parseInput(input) do
    split = String.split(input, "\n", trim: true)
    
    {
      List.first(split)
      |> String.graphemes()
      |> Enum.find_index(&(&1 == "S")),

      split
      |> Enum.map(&String.graphemes/1)
      |> Enum.zip()
      |> Enum.map(&Tuple.to_list/1)
      |> Enum.map(fn col ->
          Enum.with_index(col)
          |> Enum.filter(fn {x, _} -> x == "^" end)
          |> Enum.map(fn {_, i} -> i end)
      end)
    }
  end

  def particleStep({x, y}, splitters) do
    col = splitters |> Enum.at(x) |> Enum.filter(fn s_y -> s_y > y end)

    IO.inspect(case col do
      [] -> nil
      [first | _] -> {x, first}
    end)
  end

  def particleSim(points, splitters, hit) do
    next_braches = points
    |> MapSet.difference(hit)
    |> Enum.map(fn p -> particleStep(p, splitters) end)
    |> Enum.filter(fn r -> r != nil end)
    |> MapSet.new()

    next_hit = MapSet.union(hit, next_braches)

    IO.inspect(next_braches)

    case MapSet.size(next_braches) do
      0 -> MapSet.size(hit)
      _ -> next_braches
      |> Enum.flat_map(fn {x, y} -> [{x + 1, y}, {x-1, y}] end)
      |> MapSet.new()
      |> particleSim(splitters, next_hit)
    end
  end
  
  def partA(path) do
    # IEx.configure(inspect: [charlists: :as_lists])

    {start_x, splitters} = File.read!(path)
    |> parseInput()
    |> IO.inspect()

    particleSim(MapSet.new([{start_x, 0}]), splitters, MapSet.new())
  end


  # def particleStep({x, y}, splitters) do
  #   col = splitters |> Enum.at(x) |> Enum.filter(fn s_y -> s_y > y end)

  #   IO.inspect(case col do
  #     [] -> nil
  #     [first | _] -> {x, first}
  #   end)
  # end

  def quantum_particle_sim(points, splitters, hit) do
    next_braches = points
    |> MapSet.difference(hit)
    |> Enum.map(fn p -> particleStep(p, splitters) end)
    |> Enum.filter(fn r -> r != nil end)
    |> MapSet.new()

    next_hit = MapSet.union(hit, next_braches)

    IO.inspect(next_braches)

    case MapSet.size(next_braches) do
      0 -> 1
      _ -> next_braches
      |> Enum.flat_map(fn {x, y} -> [{x + 1, y}, {x-1, y}] end)
      |> MapSet.new()
      |> particleSim(splitters, next_hit)
    end
  end

  def partB(path) do

    {start_x, splitters} = File.read!(path)
    |> parseInput()
    |> IO.inspect()
  end

  @impl true
  def start(_type, _args) do
    # IO.puts("Part A: #{partA("input.txt")}")
    # IO.puts("Part B: #{partB("input.txt")}")
    {:ok, self()}
  end
end
