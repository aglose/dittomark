package cases

// A comment inside a companion block is not a comment of the class body: still empty.
class OnlyCompanionBlockWithComment {
    companion {
        // inside the companion block
    }
}

class OnlyCompanionBlockWithKdoc {
    companion {
        /** doc */
    }
}

class CommentBesideCompanionBlock {
    // a direct child of the body
    companion {
    }
}

class CommentAfterCompanionBlock {
    companion {
    } // trailing
}

class CommentAfterBlankLine {

    // separated by a blank line from the companion block

    companion {
    }
}

class CommentOnNextLine {
    companion {
    }
    // on its own line after it
}

class KdocBeforeCompanionBlock {
    /** doc */
    companion {
    }
}

class CommentBetweenTwoCompanionBlocks {
    companion {
    } /* trailing */ companion {
    }
}
