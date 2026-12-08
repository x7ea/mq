let msgbox(text) = (
    let Str = text in
    let "MessageBoxA" = Int in
    r#MessageBoxA(0, text, "Mq", 1) == 1
) in
