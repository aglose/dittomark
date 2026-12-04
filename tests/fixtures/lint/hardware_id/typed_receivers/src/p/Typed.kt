package p

import android.bluetooth.BluetoothAdapter
import android.bluetooth.BluetoothDevice
import android.net.wifi.WifiInfo
import android.telephony.TelephonyManager
import com.google.android.gms.common.GooglePlayServicesNotAvailableException

private val topTm: TelephonyManager? = null

class Typed(private val ctorTm: TelephonyManager, val info: WifiInfo) {
    private lateinit var member: BluetoothAdapter
    val x = ctorTm.deviceId

    fun a(tm: TelephonyManager, o: Any, device: BluetoothDevice) {
        tm.getDeviceId()
        tm.deviceId
        tm?.subscriberId
        (o as TelephonyManager).getDeviceId()
        (o as? TelephonyManager)?.getLine1Number()
        (o as TelephonyManager).simSerialNumber
        (o as TelephonyManager).getSubscriberId()
        (o as WifiInfo).getMacAddress()
        (o as WifiInfo).macAddress
        (o as BluetoothAdapter).getAddress()
        (o as BluetoothAdapter).address
        ctorTm.line1Number
        info.macAddress
        member.address
        topTm?.deviceId
        val local: TelephonyManager = tm
        local.deviceId
        listOf(tm).forEach { t: TelephonyManager -> t.deviceId }
        device.address
        device.getAddress()
        (o as WifiInfo).bssid
        tm.networkOperator
        try {
            tm.deviceId
        } catch (e: GooglePlayServicesNotAvailableException) {
            tm.deviceId
            (o as WifiInfo).macAddress
        }
    }

    fun shadow(tm: Any) {
        val info = tm as BluetoothDevice
        info.address
    }
}
