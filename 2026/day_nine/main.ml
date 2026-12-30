let filename = Sys.argv.(1)
let lines = In_channel.with_open_text filename In_channel.input_lines

type connections = bool * bool * bool * bool

let trace_of_char = function
  | '#' -> Some (false, false, false, false)
  | '.' -> None
  | '|' -> Some (true, false, true, false)
  | '-' -> Some (false, true, false, true)
  | 'F' -> Some (false, true, true, false)
  | '7' -> Some (false, false, true, true)
  | 'L' -> Some (true, true, false, false)
  | 'J' -> Some (true, false, false, true)
  | _ -> invalid_arg "BUH NOT A CHAR"

let m = List.length lines
let n = String.length (List.nth lines 0)

let border =
  Seq.concat (List.to_seq [
    Seq.init m (fun y -> (-1, y));
    Seq.init m (fun y -> (n, y));
    Seq.init n (fun x -> (x, -1));
    Seq.init n (fun x -> (x, m));
  ])
  |> Seq.map (fun pos -> (pos, Some (false, false, false, false)))

let grid = lines
  |> List.mapi (fun y row ->
    String.to_seq row
    |> Seq.mapi (fun x v -> ((x, y), trace_of_char v)))
  |> List.to_seq
  |> Seq.concat
  |> Seq.append border
  |> Hashtbl.of_seq

let bfs on_visit neighbours starts =
  let queue = Queue.create () in
  let dist = Hashtbl.create 128 in

  let visit node d =
    if not (Hashtbl.mem dist node) then begin
      Hashtbl.add dist node d;
      Queue.add (node, d) queue;
      on_visit node
    end
  in

  List.iter (fun node -> visit node 0) starts;

  while not (Queue.is_empty queue) do
    let node, d = Queue.take queue in
    neighbours node |> List.iter (fun next -> visit next (d + 1))
  done;
  dist

let starts = grid
  |> Hashtbl.to_seq
  |> Seq.filter_map (function
    | (pos, Some _) -> Some pos
    | (_, None) -> None)
  |> List.of_seq

(* Up, right, down, left. None means the side is still unknown. *)
let partial = Hashtbl.create 128

let update pos side value =
  match Hashtbl.find_opt grid pos with
  | None | Some (Some _) -> None
  | Some None ->
      let sides =
        match Hashtbl.find_opt partial pos with
        | Some sides -> sides
        | None ->
            let sides = Array.make 4 None in
            Hashtbl.add partial pos sides;
            sides
      in
      sides.(side) <- Some value;
      let count value =
        Array.fold_left (fun n side ->
          if side = Some value then n + 1 else n) 0 sides
      in
      let fill value =
        Array.iteri (fun i side ->
          if side = None then sides.(i) <- Some value) sides
      in
      if count true = 2 then fill false
      else if count false = 2 then fill true;
      match sides with
      | [| Some u; Some r; Some d; Some l |] ->
          Hashtbl.replace grid pos (Some (u, r, d, l));
          Hashtbl.remove partial pos;
          Some pos
      | _ -> None

let neighbours (x, y) =
  match Hashtbl.find_opt grid (x, y) with
  | None | Some None -> []
  | Some (Some (u, r, d, l)) ->
      [ ((x, y - 1), 2, u);
        ((x + 1, y), 3, r);
        ((x, y + 1), 0, d);
        ((x - 1, y), 1, l) ]
      |> List.filter_map (fun (pos, side, value) ->
          update pos side value)

let result = bfs (fun _ -> ()) neighbours starts

let char_of_trace = function
  | None -> '.'
  | Some (false, false, false, false) -> '#'
  | Some (true, false, true, false) -> '|'
  | Some (false, true, false, true) -> '-'
  | Some (false, true, true, false) -> 'F'
  | Some (false, false, true, true) -> '7'
  | Some (true, true, false, false) -> 'L'
  | Some (true, false, false, true) -> 'J'
  | _ -> '?'

let () =
  for y = 0 to m - 1 do
    String.init n (fun x ->
      match Hashtbl.find_opt grid (x, y) with
      | Some trace -> char_of_trace trace
      | None -> '!')
    |> print_endline
  done

let base_time = function
  | Some (true, false, true, false) -> 2
  | Some (false, true, false, true) -> 3
  | Some (false, true, true, false) -> 5
  | Some (false, false, true, true) -> 7
  | Some (true, true, false, false) -> 11
  | Some (true, false, false, true) -> 13
  | _ -> 0

let score = grid
  |> Hashtbl.to_seq
  |> Seq.map (fun ((x, y), trace) ->
    base_time trace * (1 + y + 1000 * x))
  |> Seq.fold_left ( + ) 0

let () = Printf.printf "%d\n" score

