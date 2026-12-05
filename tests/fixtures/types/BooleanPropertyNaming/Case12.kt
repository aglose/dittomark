package c12

data class Test(
    /**
     * True if the user's e-mail address has been verified; otherwise false.
     */
    @Deprecated("Don't use this", replaceWith = ReplaceWith("email_verified"))
    val emailVerified: Boolean?,
)
