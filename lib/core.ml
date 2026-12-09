let msgbox(text) = (
    let cfstr(value) = (
         let "CFStringCreateWithCString" = Str in
         r#CFStringCreateWithCString(0, value, 134217984)
    ) in
    let "CFUserNotificationDisplayAlert" = Int in
    let Str = text in let res = Box { status: 0 } in
    let _ = r#CFUserNotificationDisplayAlert(0, 0, 0, 0, 0, cfstr(text), cfstr("OK"), cfstr("Cancel"), 0, res) in
    res.status == 0
) in
