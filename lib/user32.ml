let msgbox(text) = (
    let "MessageBoxA" = Int in
    r#MessageBoxA(0, text :: Str, "Mq", 1) == 1
) in
