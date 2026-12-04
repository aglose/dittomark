package cases

class AliasCases {
    /** The old alias does not suppress in detekt 2: aliases come from the configuration. */
    @Suppress("CommentOverPrivateFunction")
    private fun aliased() {}

    /** The rule's own id does. */
    @Suppress("DocumentationOverPrivateFunction")
    private fun suppressed() {}
}
