package foo.base

import androidx.fragment.app.DialogFragment
import androidx.fragment.app.Fragment

open class BaseFragment : Fragment()

open class BaseDialog : DialogFragment()

open class Deeper : BaseFragment()

open class Secondary : java.io.Serializable, BaseFragment {
    constructor() : super()
}

interface Listener

open class NotAFragment

class Outer {
    open class NestedFragment : Fragment()
}

typealias AliasFragment = Fragment
typealias AliasDialog = BaseDialog
