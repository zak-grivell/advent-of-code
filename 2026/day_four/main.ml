let filename = Sys.argv.(1)
let s = (In_channel.with_open_text filename In_channel.input_all)  
  |> String.to_seq
  |> Seq.filter (fun c -> c <> '\n' && c <> '\r')
  |> String.of_seq

(*Find the minium repeating instruction that matches str (doesnt have to be perfect length)*)

 let ceil_div a b = (a + b - 1) / b
let get_or s i =
  if i < String.length s then Some s.[i]
  else None

let range a b = Seq.ints a |> Seq.take b

let all_equal seq =
  match Seq.uncons seq with
  | None -> true
  | Some (first, rest) -> Seq.for_all (( = ) first) rest

let prod = range 1 (String.length s)
      |> Seq.filter(fun jump -> 
          let n = ceil_div (String.length s) jump in

          range 0 jump
          |> Seq.map(fun offset -> 
            range 0 n
            |> Seq.filter_map
          (fun i -> get_or s (offset + i * jump))
            |> Seq.filter(fun c -> c <> '?')
            |> all_equal
          )
          |> Seq.for_all Fun.id
      )
      |> Seq.uncons
      |> Option.get
      |> fst
 

let () = Printf.printf "%d \n" prod

