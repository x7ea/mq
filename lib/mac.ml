let msgbox(text) = (
    let "CFStringCreateWithCString" = Str in
    let "CFUserNotificationDisplayAlert" = Int in

    let Str = text in
    let
    CFUserNotificationDisplayAlert(0, 0, NULL, NULL, NULL, CFSTR("Mq"), CFSTR(text), CFSTR("OK"), CFSTR("キャンセル"), NULL, &response)
)
