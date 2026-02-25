defmodule Solution do
  use Application
  use Bitwise


  def splitRowA(arr) do
    [first | rest] = arr
    middle = Enum.slice(rest, 0..length(rest)-2)

    expected_pattern = first
    |> String.replace(~r/[\[\]]/, "")
    |> String.graphemes()
    |> Enum.map(fn c -> if c == "#", do: 1, else: 0 end)

    n = length(expected_pattern)

    matrices_rows = Enum.map(middle, fn mat ->
      nums =
        mat
        |> String.replace(~r/[()]/, "")
        |> String.split(",", trim: true)
        |> Enum.filter(&(&1 != ""))
        |> Enum.map(&String.to_integer/1)
        |> MapSet.new()

      Enum.map(0..(n-1), fn i -> if MapSet.member?(nums, i), do: 1, else: 0 end)
      |> IO.inspect()
  end)

  {expected_pattern |> Integer.undigits(2), matrices_rows}
end

  def parseInputA(str) do
    String.split(str, "\n", trim: true)
    |> Enum.map(&String.split(&1, " ", trim: true))
    |> Enum.map(&splitRowA/1)
  end

  
  def k_permutations(_, 0), do: [[]]
  def k_permutations(list, k) do
    Enum.flat_map(list, fn x ->
      rest = Enum.reject(list, &(&1 == x))

      Enum.map(k_permutations(rest, k - 1), fn perm ->
        [x | perm]
      end)
    end)
  end

  def solve_row({pat, mat}, k) when k > length(mat), do: -1
  def solve_row({pat, mat}, k) do
      IO.inspect(k)
    
      sol_found = k_permutations(mat,k)
      |> Enum.map(&Enum.reduce(&1, fn x, acc -> x ^^^ acc end))
      |> Enum.any?(fn v -> v == pat end)

      case sol_found do
        true -> k
        false -> solve_row({pat, mat}, k + 1)
      end
  end
  
  def partA(path) do
    machines = File.read!(path)
    |> parseInputA()
    |> Enum.map(&solve_row(&1, 1))
    |> Enum.sum()
    
  end

  def partB(_path) do
  end

  @impl true
  def start(_type, _args) do
    IO.puts("Part A: #{partA("test.txt")}")
    # IO.puts("Part B: #{partB("input.txt")}")
    {:ok, self()}
  end
end
