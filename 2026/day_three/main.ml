let filename = Sys.argv.(1)
let lines = In_channel.with_open_text filename In_channel.input_lines

let point_tbl = Hashtbl.create 4096
let points_list = ref []

let () =
  List.iteri
    (fun y row ->
      String.iteri
        (fun x v ->
          if v = '#' then (
            Hashtbl.replace point_tbl (x, y) ();
            points_list := (x, y) :: !points_list))
        row)
    lines

let points = Array.of_list !points_list

let n =
  let len = Array.length points in
  let count = ref 0 in
  for i = 0 to len - 1 do
    let x1, y1 = points.(i) in
    for j = 0 to len - 1 do
      if i <> j then
        let x2, y2 = points.(j) in
        let dx = x2 - x1 in
        let dy = y2 - y1 in
        let x3 = x1 - dy and y3 = y1 + dx in
        let x4 = x2 - dy and y4 = y2 + dx in
        if Hashtbl.mem point_tbl (x3, y3) && Hashtbl.mem point_tbl (x4, y4) then
          incr count
    done
  done;
  !count / 4

let () = Printf.printf "%d\n" n

