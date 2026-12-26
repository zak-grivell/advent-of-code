let print_seq s = 
let () = Printf.printf("[") in
let () = Seq.iter (Printf.printf "%d ,") s in
let () = Printf.printf("]\n") in
s

type point = int * int

let add_points (x1,y1) (x2,y2) = (x1+x2, y1+y2)
let div_points (x,y) d = (x/d,y/d)

let observe f li = let () = Seq.iter f li in li

type instruction =
    | Absolute of string * point 
    | Relative of string * string * point    
    | Between of string * string * string

let parse_coord str = String.split_on_char ',' str 
  |> List.map int_of_string 
  |> function | [x;y] -> (x,y)
              | _ -> invalid_arg "evil"


let filename = Sys.argv.(1)
let lines = In_channel.with_open_text filename In_channel.input_lines

let parsed = lines
  |> List.map (String.split_on_char ' ')  
  |> List.map (function 
    | [x; "is"; "at"; coords] -> [Absolute (x, parse_coord coords)]
    | [x; "is"; coords; "from"; y] -> [Relative (x, y, parse_coord coords); Relative (y, x, div_points (parse_coord coords) (-1))]
    | [x; "is"; "between"; y; "and"; z] -> [Between (x,y,z)]
    | _ -> invalid_arg "more evil"
  )
  |> List.flatten

let known_nodes = parsed 
  |> List.filter_map (function 
    | Absolute (x, coords) -> Some(x,coords)
    | _ -> None
) |> List.to_seq
  |> Hashtbl.of_seq

let edges = Hashtbl.create 100

let () =
  parsed |> List.iter (function
    | Relative (_, y, _) as instr ->
        Hashtbl.add edges y instr
    | Between (_, y, z) as instr ->
        Hashtbl.add edges y instr;
        Hashtbl.add edges z instr
    | Absolute _ -> ())

let by_name =
  parsed
  |> List.to_seq
  |> Seq.map (function
    | (Absolute (x, _) | Relative (x, _, _) | Between (x, _, _)) as instr ->
        (x, instr))
  |> Hashtbl.of_seq

let rec bfs locations queue =
  let next =
    queue
    |> Seq.flat_map (fun current ->
        Hashtbl.find_all edges current |> List.to_seq)
    |> Seq.filter_map (function
    | Relative (x, y, c) when not (Hashtbl.mem locations x) ->
        Hashtbl.replace locations x (add_points (Hashtbl.find locations y) c);
        Some x
    | Between (x, y, z)
      when not (Hashtbl.mem locations x)
        && Hashtbl.mem locations y && Hashtbl.mem locations z ->
        let p = add_points (Hashtbl.find locations y)
                           (Hashtbl.find locations z) in
        Hashtbl.replace locations x (div_points p 2);
        Some x
    | _ -> None)    |> List.of_seq
  in
  match next with
  | [] -> ()
  | _ -> bfs locations (List.to_seq next)

let () =
  let initial = Hashtbl.to_seq_keys known_nodes |> List.of_seq in
  bfs known_nodes (List.to_seq initial)

let (x,y) = Hashtbl.find known_nodes "X" 

let () = Printf.printf "%d %d" x y


