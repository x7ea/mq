let msgbox(text) = (
    let CFSTR(value) = (
         let "CFStringCreateWithCString" = Str in
         CFStringCreateWithCString(0, value, 134217984)
    ) in
    let "CFUserNotificationDisplayAlert" = Int in
    let Str = text in let res = { status: 0 } in
    let mq = CFSTR("Mq") in let text = CFSTR(text) in let ok = CFSTR("OK") in let cancel = CFSTR("Cancel") in
    let _ = CFUserNotificationDisplayAlert(0, 1, 0, 0, 0, mq, text, ok, cancel, 0, res) in
    res.status == 1
) in
