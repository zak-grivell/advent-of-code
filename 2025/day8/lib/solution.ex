

defmodule Solution do
  use Application

  def parseInput(str) do
    String.split(str, "\n", trim: true)
    |> Enum.map(fn line ->
      String.split(line, ",")
      |> Enum.map(&String.to_integer/1)
      |> List.to_tuple()      
    end)
  end

  def merge_sets(sets, a, b) do
    {a_set, others} = Enum.split_with(sets, &MapSet.member?(&1, a))
    {b_set, remaining} = Enum.split_with(others, &MapSet.member?(&1, b))

    case {a_set, b_set} do
      {[], []} -> [MapSet.new([a, b]) | sets]
      {[as], []} -> [MapSet.put(as, b) | remaining]
      {[], [bs]} -> [MapSet.put(bs, a) | remaining]
      {[as], [bs]} when as == b -> sets
      {[as], [bs]} -> [MapSet.union(as, bs) | remaining]
    end
  end
  
  def partA(path) do
    points = File.read!(path)
    |> parseInput()

    points
    |> Enum.with_index()
    |> Enum.flat_map(fn {x, i} -> Enum.zip(Stream.cycle([x]), Enum.slice(points, i+1..length(points))) end)
    # |>IO.inspect()
    |> Enum.sort_by(fn {{ x_1, y_1, z_1 }, { x_2, y_2, z_2 }} ->
      dx = x_2 - x_1
      dy = y_2 - y_1
      dz = z_2 - z_1

      dx ** 2 + dy ** 2 + dz ** 2
    end, :asc)
    |> Enum.take(1000)
    |> Enum.reduce([], fn {a, b}, acc ->
        merge_sets(acc, a, b)
    end)
    |> IO.inspect()
    |> Enum.map(&MapSet.size/1)
    |> Enum.sort(:desc)
    |> IO.inspect()
    |> Enum.take(3)
    |> Enum.product()
  end
    
  def recurse_join([], [{a,b} | rest], i, n) do
     recurse_join([MapSet.new([a, b])], rest, i, n)
  end

  def recurse_join(groups, [{a,b} | rest], i, n) do
      ne = merge_sets(groups, a, b)

      case ne  do
        [group] -> case MapSet.size(group) do
          ^n -> {a, b}
          _ -> recurse_join(ne, rest, i+1, n)
        end
        _ -> recurse_join(ne, rest, i+1, n)
      end
  end  

  def partB(path) do
    points = File.read!(path)
    |> parseInput()

    num = length(points)

    clostest_points = points
    |> Enum.with_index()
    |> Enum.flat_map(fn {x, i} -> Enum.zip(Stream.cycle([x]), Enum.slice(points, i+1..length(points))) end)
    |> Enum.sort_by(fn {{ x_1, y_1, z_1 }, { x_2, y_2, z_2 }} ->
      dx = x_2 - x_1
      dy = y_2 - y_1
      dz = z_2 - z_1

      dx ** 2 + dy ** 2 + dz ** 2
    end, :asc)

    IO.inspect(num)

    p = recurse_join([], clostest_points, 0, num)

    IO.inspect(p)

    {{x1, _, _}, {x2, _, _}} = p

    x1 * x2
  end

  @impl true
  def start(_type, _args) do
    # IO.puts("Part A: #{partA("input.txt")}")
    IO.puts("Part B: #{partB("input.txt")}")
    {:ok, self()}
  end
end
