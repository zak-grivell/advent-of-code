# defmodule Cache do
#   def cache_function(inital_args, func) do
#     mp = Map.new()

#     res = func.(inital_args)

#     mp.put(inital_ags, res)

#     res
#   end

#   def call(args, func, cache \\ %{}) do
#     result = case mp.get(args) do
#       nil -> func.(args)
#       val -> val
#     end

#     cache.put(result)

    
# end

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

  def next_splitter({x, y}, splitters) do
    case Enum.at(splitters, x) |> Enum.filter(fn splitter_y -> splitter_y > y end) do
      [] -> nil
      [first | _] -> first
    end
  end

  def create_tree(map, {_, nil}, _) do map end
  def create_tree(map, {x, y}, splitters) do
    case Map.get(map, {x,y}) do
      nil ->
        left = {x+1, next_splitter({x+1, y}, splitters)}
        right = {x-1, next_splitter({x-1, y}, splitters)}

        map
        |> Map.put({x,y}, [left, right])
        |> create_tree(left, splitters)
        |> create_tree(right, splitters)
      _ -> map
    end
  end
  
  def partA(path) do
    {start_x, splitters} = File.read!(path)
    |> parseInput()

    create_tree(Map.new(), {start_x, 0}, splitters)
    |> Map.size()
  end

  def traverse_tree(map, {x, nil}, _) do Map.put(map, {x, nil}, 1) end
  def traverse_tree(map, point, tree) do
    case Map.get(map, point) do
      nil ->
        [c1, c2] = Map.get(tree, point)

        new_map = traverse_tree(map, c1, tree)
        |> traverse_tree(c2, tree)
        
        Map.put(new_map, point, Map.get(new_map, c1) + Map.get(new_map, c2))
      _ -> map
    end

  end

  def partB(path) do
    {start_x, splitters} = File.read!(path)
    |> parseInput()

    tree = create_tree(Map.new(), {start_x, 0}, splitters)

    traverse_tree(Map.new(), {start_x, 0}, tree)
    |> Map.get({start_x, 0})  
  end

  @impl true
  def start(_type, _args) do
    # IO.puts("Part A: #{partA("input.txt")}")
    IO.puts("Part B: #{partB("input.txt")}")
    {:ok, self()}
  end
end
