package c27

class Test {
    /**
     * True if the user's e-mail address has been verified; otherwise false.
     */
    @Deprecated("Don't use this", replaceWith = ReplaceWith("email_verified"))
    var emailVerified: Boolean? = false
}
