let msgbox(text) = (
    let s(value) = (
         let "CFStringCreateWithCString" = Str in
         CFStringCreateWithCString(NULL, value, 134217984)
    ) in

    let "CFUserNotificationDisplayAlert" = Int in
    let Str = text in let res = { status: 0 } in
    CFUserNotificationDisplayAlert(0, 0, 0, 0, 0, s("Mq"), s(text), s("OK"), s("Cancel"), 0, res)
)
