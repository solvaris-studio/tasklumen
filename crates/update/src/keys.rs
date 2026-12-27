//! The public keys that decide which releases Tasklumen accepts. This file is the only place for
//! them.

/// First the release key and then the recovery key, each as the 64 hex digits that
/// `tasklumen-release new-key` prints, with a blank between them.
///
/// The secret halves are only with the maintainer. A change here decides whose updates every later
/// copy takes, so the maintainer compares both with the output of `new-key` before the merge.
/// `tools/release/README.md` says what to do when a key is lost or stolen.
pub(crate) const PUBLIC: Option<&str> = Some(
    "c0f495cf033402e8f5be1b292fd0dee2d8e0615aa3d0af8e4f5b26b7ef5a7037 8ffe62eb87f02ba8b720af0022cbd4c474c22035ddf897a65796520b3ccc2a73",
);
