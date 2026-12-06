let "MessageBoxA" = Int in

let msgbox(text) = (
    let Str = text in
    MessageBoxA(0, text, "mq", 1) == 1
) in
