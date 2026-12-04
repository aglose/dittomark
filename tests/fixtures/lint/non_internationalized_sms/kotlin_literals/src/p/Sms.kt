package p

import android.app.PendingIntent
import android.telephony.SmsManager

class MySender {
    fun sendTextMessage(a: String, b: String?, c: String, d: Any?, e: Any?) {}
    fun sendTextMessage(a: String) {}
    fun self() {
        sendTextMessage("123", null, "x", null, null)
        this.sendTextMessage("123", null, "x", null, null)
    }
}

fun f(sms: SmsManager, n: String, pi: PendingIntent?, parts: ArrayList<String>) {
    sms.sendTextMessage("001234567", null, "Hello", null, null)
    sms.sendTextMessage("+41001234567", null, "Hello", null, null)
    sms.sendTextMessage(n, null, "Hello", null, null)
    sms.sendTextMessage("$n", null, "Hello", null, null)
    sms.sendTextMessage("1$n", null, "Hello", null, null)
    sms.sendTextMessage("", null, "Hello", null, null)
    sms.sendTextMessage("""123""", null, "Hello", null, null)
    sms.sendTextMessage("12\n", null, "Hello", null, null)
    sms.sendTextMessage("+123", null, "Hello", null, null)
    sms.sendTextMessage("1", null, "Hello", null, null)
    sms.sendTextMessage(("123"), null, "Hello", null, null)
    sms?.sendTextMessage("123", null, "Hello", null, null)
    SmsManager.getDefault().sendTextMessage("123", null, "Hello", null, null)
    sms.sendTextMessage("123", null, "Hello", null, null, 5L)
    sms.sendMultipartTextMessage("123", null, parts, null, null)
    sms.sendMultipartTextMessage("+123", null, parts, null, null)
    with(sms) { sendTextMessage("123", null, "Hello", null, null) }
    MySender().sendTextMessage("123", null, "x", null, null)
    MySender().sendTextMessage("123")
    sms.sendTextMessage("1" + "2", null, "Hello", null, null)
    sms.sendTextMessage('1'.toString(), null, "Hello", null, null)
    sms.sendTextMessage(
        "123", null, "Hello", null, null)
}

class Holder(val sms: SmsManager, val u: Unit = sms.sendTextMessage("777", null, "Hello", null, null))
