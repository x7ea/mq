let "MessageBoxA" = Int in

let msgbox(text) = (
    let Str = text in
    MessageBoxA(0, text, "Mq", 1) == 1
) in
