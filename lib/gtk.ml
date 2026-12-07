let msgbox(content) = (
    let "gtk_init" = None in
    let "gtk_dialog_run" = Int in
    let "gtk_message_dialog_new" = None in
    let "gtk_widget_destroy" = None in

    let Str = content in
    let _ = gtk_init(0, 0) in
    let dialog = gtk_message_dialog_new(0, 4, 0, 5, content) in
    let statusCode = gtk_dialog_run dialog in
    let _ = gtk_widget_destroy dialog in
    statusCode == 4294967291
) in
