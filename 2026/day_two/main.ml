let filename = Sys.argv.(1)

  let debug_f xs =
  List.iter (Printf.printf "%d ") xs;
  print_newline ();
  xs

let to_index = function
  | 'r' -> 0
  | 'o' -> 1
  | 'y' -> 2
  | 'g' -> 3
  | 'b' -> 4
  | 'v' -> 5
  | _   -> -1

let rec map_pairwise f = function
  | a :: (b :: _ as rest) ->
      f a b :: map_pairwise f rest
  | _ -> []

let s =
  In_channel.with_open_text filename (fun file ->
    ("r" ^ In_channel.input_all file)
    |> String.to_seq
    |> Seq.map to_index
    |> Seq.filter (fun x -> x >= 0)
    |> List.of_seq
    |> List.sort(fun a b -> compare b a)
    |> map_pairwise (fun a b ->
     match (b - a + 6) mod 6 with
     | 0 -> 6
     | x -> x)
    |> List.fold_left (+) 0
  )

let () = Printf.printf "Part one: %d\n" s



