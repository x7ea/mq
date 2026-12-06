let "MessageBoxA" = Int in

let msgbox(text) = (
    MessageBoxA(0, text, "mq", 1) == 1
) in
