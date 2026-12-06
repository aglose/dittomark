@file:Suppress("DEPRECATION")

package test.pkg

import android.annotation.SuppressLint
import android.app.Fragment

open class ValidFragment : Fragment()

abstract class AbstractFragment(val x: Int) : Fragment()

sealed class SealedFragment(val x: Int) : Fragment()

private class PrivateFragment : Fragment()

internal class InternalFragment : Fragment()

class Outer {
    class NestedValid : Fragment()
    inner class InnerFragment : Fragment()
    protected class ProtectedFragment : Fragment()
    private class PrivateNestedFragment : Fragment()
    class NestedNonDefault(val x: Int) : Fragment()
}

class PrivateDefaultCtor private constructor() : Fragment()

internal class InternalDefaultCtor internal constructor() : Fragment()

class PublicWithInternalDefaultCtor internal constructor() : Fragment()

class NonDefaultCtor(val x: Int) : Fragment()

class DefaultArgsCtor(val x: Int = 0) : Fragment()

class JvmOverloadsCtor @JvmOverloads constructor(val x: Int = 0) : Fragment()

class SecondaryCtors : Fragment {
    constructor() : super()
    constructor(x: Int) : super()
}

class SecondaryOnlyNonDefault : Fragment {
    constructor(x: Int) : super()
}

class SecondaryPrivateDefault : Fragment {
    private constructor() : super()
    constructor(x: Int) : super()
}

class IndirectFragment(val x: Int) : ValidFragment()

object ObjectFragment : Fragment()

class NotAFragment(val x: Int)

@SuppressLint("ValidFragment")
private class SuppressedFragment : Fragment()

fun makeAnon(): Fragment {
    return object : Fragment() {}
}

fun makeLocal(): Fragment {
    class LocalFragment : Fragment()
    return LocalFragment()
}
