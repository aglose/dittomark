package app.pkg

import android.content.Context
import android.preference.Preference
import android.preference.CheckBoxPreference

open class MyPref(c: Context) : Preference(c)
class MyCheck(c: Context) : CheckBoxPreference(c)
class NotPref
class Outer {
    class Nested(c: Context) : MyPref(c)
}
typealias PrefAlias = android.preference.SwitchPreference
class ViaAlias(c: Context) : PrefAlias(c)
