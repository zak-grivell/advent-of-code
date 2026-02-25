defmodule Solution do
  use Application

  def parse_grid([_ | grid]) do
      shape = grid
      |> Enum.with_index()
      |> Enum.flat_map(fn {row, y} ->
        String.graphemes(row)
        |> Enum.with_index()
        |> Enum.filter(fn {v, _} -> v=="#" end)
        |> Enum.map(fn {_, x} -> {x - 1, y - 1} end)
      end)

      transforms = [
          [[1, 0], [0, 1]],     
          [[-1, 0], [0, 1]],    
          [[1, 0], [0, -1]],    
          [[-1, 0], [0, -1]],   
          [[0, -1], [1, 0]],    
          [[0, 1], [-1, 0]],    
          [[0, 1], [1, 0]],     
          [[0, -1], [-1, 0]],   
      ]

      Enum.map(transforms, fn [[a,b], [c,d]] ->
        Enum.map(shape, fn {x, y} -> { x * a + y * b + 1, x * c + y * d + 1 } end)
        |> MapSet.new()
      end)
      |> Enum.uniq()
  end

  def points_on_grid(n, m) do
      Enum.flat_map(0..(m-1), fn y ->
        Enum.map(0..(n-1), fn x ->
          {x, y}
        end)
      end)
      |> MapSet.new()
  end

  def offset_shape(points, {dx, dy}) do
    points
    |> Enum.map(fn {x, y} -> {x + dx, y + dy} end)
    |> MapSet.new()
  end

  def cartesian_product(arr1, arr2) do
    Stream.flat_map(arr1, fn v1 ->
      Stream.map(arr2, fn v2 ->
        {v1, v2}
      end)
    end)
  end

  
  def grid_step(_, [], _, _) do true end
  def grid_step(grid, [to_place_varients | remaining], n, m) do
    offsets = points_on_grid(n, m)

    cartesian_product(offsets, to_place_varients)
    |> Stream.map(fn {offset, varient} -> offset_shape(varient, offset) end)
    |> Stream.filter(fn object -> MapSet.subset?(object, grid) end)
    |> Stream.map(fn object -> grid_step(
        MapSet.difference(grid, object),
        remaining,
        n,
        m
    ) end)
    |> Enum.any?()
  end

  def parse_input(str) do
    [regions_str | shapes_input] = str |> String.split("\n\n")
    |> Enum.reverse()

    shapes = shapes_input
    |> Enum.reverse()
    |> Enum.map(&String.split(&1, "\n"))
    |> Enum.map(&parse_grid/1)
    
    regions = regions_str
    |> String.split("\n", trim: true)
    |> Enum.map(fn line ->
        [size, shape_indexes] = String.split(line, ":")
        [n,m] = String.split(size, "x") |> Enum.map(&String.to_integer/1)

        grid = points_on_grid(n,m)
        
        ojects = shape_indexes
        |> String.split(" ", trim: true)
        |> Enum.map(&String.to_integer/1)
        |> Enum.with_index()
        |> Enum.flat_map(fn {v, i} ->
          if v > 0, do: List.duplicate(i, v), else: []
        end)
        |> Enum.map(fn i -> Enum.at(shapes,i) end)
        
        { grid, ojects, n, m }
    end)

    regions
  end
  
  def partA(path) do
    File.read!(path)
    |> parse_input()
    |> Stream.map(fn { grid, objects, n, m } -> IO.inspect(grid_step(grid, objects, n, m)); IO.inspect(n) end)
    |> Stream.filter(& &1)
    |> Enum.count()
  end

  @impl true
  def start(_type, _args) do
    IO.puts("Part A: #{partA("test.txt")}")
    {:ok, self()}
  end
end
