let msgbox(text) = (
    let cfstr(value) = (
         let "CFStringCreateWithCString" = Str in
         r#CFStringCreateWithCString(0, value, 134217984)
    ) in
    let "CFUserNotificationDisplayAlert" = Int in
    let Str = text in let res = Box { status: 0 } in
    let _ = (
        let text = cfstr(text) in let ok = cfstr("OK") in let cancel = cfstr("Cancel") in
        r#CFUserNotificationDisplayAlert(0, 0, 0, 0, 0, text, ok, cancel, 0, res)
    ) in
    res.status == 0
) in
