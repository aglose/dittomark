package p

import android.os.Build
import android.os.Build.SERIAL
import android.os.Build.SERIAL as SER
import android.os.Build.VERSION

object Other { const val SERIAL = "x" }

class Serials {
    fun a(): List<Any> = listOf(
        Build.SERIAL,
        SERIAL,
        SER,
        android.os.Build.SERIAL,
        (Build).SERIAL,
        Other.SERIAL,
        Build.MODEL,
        VERSION.SDK_INT,
        Build::class.java,
    )
}
