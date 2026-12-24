let filename = Sys.argv.(1)
module IntSet = Set.Make(Int)

let digit_of_char c = int_of_char c - int_of_char '0'

let f s =
  match String.trim s |> String.to_seq |> List.of_seq with
  | [ '['; x; ']' ] -> fun y -> y * 10 + digit_of_char x
  | [ '['; '*'; x; ']' ] -> fun y -> y * digit_of_char x
  | [ '['; '/'; x; ']' ] -> fun y -> y / digit_of_char x
  | [ '['; x; '-'; '>'; y; ']' ] ->
      fun z ->
        string_of_int z
        |> String.map (fun c -> if c = x then y else c)
        |> int_of_string
  | [ '['; 'o'; 'c'; 't'; ']' ] ->
      fun x -> Printf.sprintf "%o" x |> int_of_string
  | [ '['; 'b'; 'k'; 's'; 'p'; ']' ] -> fun x -> x / 10
  | _ -> fun x -> x

let operations = In_channel.with_open_text filename In_channel.input_all
  |> String.split_on_char ' '
  |> List.map f    
  |> fun ops -> (fun x -> x) :: ops

let rec dfs neighbours visited node =
  if IntSet.mem node visited then
    visited
  else
    let visited = IntSet.add node visited in
    List.fold_left
      (dfs neighbours)
      visited
      (neighbours node)

let neighbours x = List.map (fun op -> op x) operations |> List.filter
(fun x -> log10 (float_of_int x) < 4.0)

let visited = dfs neighbours IntSet.empty 0

let sum = visited |> IntSet.to_seq |> Seq.fold_left (+) 0 

let () = Printf.printf "%d \n" sum
