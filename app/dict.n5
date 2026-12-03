let dict = {
    msg: "Hello",
    date: 3.14,
    nest: { inner: 1968 }
} in

let print(this) = (printf(
    "msg = %s, date = %g\n",
    this.msg, this.date
)) in
let print(this) = (printf(
    "nest(%ld)\n", 
    this.inner
)) in

let _ = print(dict) in
let _ = print(dict.nest) in

let dict.msg = "Good" in
let dict.date = dict.date * 2.5 in
let _ = print(dict) in

let dict.nest.inner = 1956 in
print(dict.nest)
