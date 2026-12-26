let filename = Sys.argv.(1)
let lines = In_channel.with_open_text filename In_channel.input_lines
module IntSet = Set.Make(Int)

let unique s = IntSet.of_seq s |> IntSet.to_seq
let unique_list s = IntSet.of_list s |> IntSet.to_list
let observe f s = let () = List.iter f s in s

let print_seq s = 
let () = Printf.printf("[") in
let () = Seq.iter (Printf.printf "%d ,") s in
let () = Printf.printf("]\n") in
s


let input = lines
  |> List.map  (String.split_on_char '-')
  |> List.map (fun arr -> (
    List.nth arr 0 |> int_of_string, 
    List.nth arr 1 
    |> String.split_on_char ',' 
    |> List.map int_of_string
  ))

let map = input 
|> List.map (fun (k,v) ->  
    List.map (fun x -> [(k,x); (x,k)]) v
    |> List.flatten
)
|> List.flatten

let tbl = Hashtbl.create 100 

let () =  map
  |> List.iter(fun (k, v) -> 
    Hashtbl.add tbl k v
  ) 

let () = Hashtbl.to_seq_keys tbl
|> Seq.iter(fun k -> 
    let () = Printf.printf "%d: " k in
    let () = Hashtbl.find_all tbl k
    |> List.iter (fun x -> Printf.printf "%d, " x) in
    Printf.printf("\n") 
) 

let corners = Hashtbl.to_seq_keys tbl
|> Seq.filter (fun k -> (Hashtbl.find_all tbl k |> List.length) = 2)
|> unique
|> List.of_seq


let rec bfs visited n queue = if List.is_empty queue
   then 
    ()
else queue
|> observe (fun x -> Printf.printf "%d %d \n" n x)
|> List.map (Hashtbl.find_all tbl) 
|> List.flatten
|> unique_list
|> List.to_seq
|> print_seq
|> List.of_seq
|> List.filter (fun k -> (Hashtbl.mem visited k = false))
|> observe (fun k -> Hashtbl.add visited k n)
|> bfs visited (n+1)

let vis = Hashtbl.of_seq (List.to_seq corners |> Seq.map(fun k -> (k,0)))

let () = bfs vis 1 corners

let () = Hashtbl.to_seq_keys vis
|> Seq.iter(fun k -> 
    Printf.printf "%d: %d \n" k (Hashtbl.find vis k)
)

let count = Seq.fold_left
    (fun acc x -> if Hashtbl.find vis x > Hashtbl.find vis acc then x else acc)
    1
    (Hashtbl.to_seq_keys vis)

let () = Printf.printf "%d \n" count 

let d = [
  (Hashtbl.find vis count) - (Hashtbl.find vis 1);
  (Hashtbl.find vis count) - (Hashtbl.find vis 2);
  (Hashtbl.find vis count) - (Hashtbl.find vis 3);
]

let () = d |> List.to_seq |> print_seq |> Seq.iter(fun x -> ())
