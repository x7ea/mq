let msgbox(text) = (
    let Str = text in
    let "MessageBoxA" = Int in
    MessageBoxA(0, text, "Mq", 1) == 1
) in
