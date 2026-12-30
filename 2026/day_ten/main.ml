let filename = Sys.argv.(1)
module IntSet = Set.Make(Int)
  
let lines = In_channel.with_open_text filename In_channel.input_lines

type grid = 
    | Grid of int option
    | Wall

let grid = lines
  |> List.mapi(fun y row -> String.to_seq row 
    |> Seq.mapi (fun x v -> 
        ((x,y), v) 
    ) |> List.of_seq
  ) 
  |> List.flatten
  |> List.to_seq
  |> Hashtbl.of_seq


let ranked (rank : 'v list -> 'a) (seq : ('k * 'v) Seq.t) : ('k * 'v) Seq.t =
  let tbl = Hashtbl.create 16 in
  Seq.iter (fun (k, v) -> Hashtbl.add tbl k v) seq;
  Hashtbl.to_seq_keys tbl
  |> List.of_seq
  |> List.sort_uniq compare
  |> List.to_seq
  |> Seq.map (fun key -> (key, rank (Hashtbl.find_all tbl key)))

let bfs starts adjacent visited = 
    starts
    |> Seq.flat_map (fun s ->
      adjacent s |> Seq.map (fun n -> (n, s)))
    |> ranked (fun parents ->
      List.fold_left (fun a b ->
        min a (Hashtbl.find visited b)
      ) max_int parents)

let map = Hashtbl.to_seq grid
|> Seq.map (fun ((x,y), v) -> ((x,y), match v with 
    | 'S' -> Grid(Some(0))
    | '@' -> Grid(None) 
    | '#' -> Wall
    | '.' -> Grid(None)
    | _ -> invalid_arg "YOUR BAD"
)) 
|> Hashtbl.of_seq 

(*
#############
#@S.......S@#
###.#########
#######


*)
