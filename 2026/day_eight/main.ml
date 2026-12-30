let () = Printexc.record_backtrace true

let filename = Sys.argv.(1)
let lines = In_channel.with_open_text filename In_channel.input_lines
  |> List.filter_map (String.split_first ~sep:":")
  |> List.map (fun (before, after) -> String.trim after)

let () = lines |> List.iter(Printf.printf "%s \n")

let seed = List.nth lines 0

let dbg f s = let () = f s in s

let start = (int_of_string (List.nth lines 1))

let length = int_of_string (List.nth lines 2)

let t = sqrt ((1. /. 4.) -. 2. *. float_of_int ((String.length seed) - start - length)) -. 1./.2.
  |> ceil
  |> Float.to_int

let rec op n s = if n == t+1 then s else
  let used = String.sub s 1 ((String.length s)-1) in

  String.sub s 0 n 
    |> String.to_seq 
    |> List.of_seq 
    |> List.rev 
    |> List.to_seq 
    |> String.of_seq
    |> String.cat used
    |> op (n+1) 

let () = Printf.printf "%s \n" seed

let result = op 1 seed



let offset = (t * (t-1)) / 2
let () = Printf.printf "%s \n" (String.sub result (start-t-1) length)
