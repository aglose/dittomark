package cases

class AliasCases {
    /** The old alias does not suppress in detekt 2: aliases come from the configuration. */
    @Suppress("CommentOverPrivateProperty")
    private val aliased = 1

    /** The rule's own id does. */
    @Suppress("DocumentationOverPrivateProperty")
    private val suppressed = 1
}
