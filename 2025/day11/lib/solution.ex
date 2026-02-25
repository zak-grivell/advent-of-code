defmodule Solution do
  use Application

  def recursive_find("out", _) do 1 end
  def recursive_find(node, map) do
    next = map
    |> Map.get(node)

    case (next) do
      nil -> 0
      _ -> Enum.map(next, fn x ->
        recursive_find(x, map)
      end)
      |> Enum.sum()
    end
  end


    
  
  def partA(path) do
    machines = File.read!(path)
    |> String.replace(":", "")
    |> String.split("\n", trim: true)
    |> Enum.map(&String.split/1)
    |> Enum.map(fn [device | outputs] ->
      {device, outputs}
    end)
    |> Map.new()

    recursive_find("you", machines)
  end

  def parallel_map(enum, fun) do
    enum
    |> Task.async_stream(fun, max_concurrency: System.schedulers_online(),
     timeout: :infinity)
    |> Enum.map(fn {:ok, v} -> v end)
  end
  
  def recursive_find_must_hit("out", _, {fft_found, dac_found}) do
    case fft_found and dac_found do
      true -> 1
      false -> 0
    end
  end
  
  def recursive_find_must_hit(node, map, {fft_found, dac_found}) do
    next_fft_found = node == "fft"
    next_dac_found = node == "dac"

    next = map
    |> Map.get(node)

    case (next) do
      nil -> 0
      _ -> Enum.map(next, fn x ->
        recursive_find_must_hit(x, map, { next_fft_found, next_dac_found })
      end)
      |> Enum.sum()
    end
  end
  
  def partB(path) do
    machines = File.read!(path)
    |> String.replace(":", "")
    |> String.split("\n", trim: true)
    |> Enum.map(&String.split/1)
    |> Enum.map(fn [device | outputs] ->
      {device, outputs}
    end)
    |> Map.new()

    recursive_find_must_hit("svr", machines, {false, false})
  end


  @impl true
  def start(_type, _args) do
    # IO.puts("Part A: #{partA("input.txt")}")
    IO.puts("Part B: #{partB("input.txt")}")
    {:ok, self()}
  end
end
