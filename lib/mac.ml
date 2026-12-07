let msgbox(text) = (
    let CFSTR(value) = (
         let "CFStringCreateWithCString" = Str in
         CFStringCreateWithCString(NULL, value, 134217984)
    ) in

    let "CFUserNotificationDisplayAlert" = Int in
    let Str = text in let res = { status: 0 } in
    CFUserNotificationDisplayAlert(0, 0, 0, 0, 0,
        CFSTR("Mq"), CFSTR(text), CFSTR("OK"), CFSTR("Cancel"), 0, res
    )
) in
