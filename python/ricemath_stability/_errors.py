# Copyright 2026 Kevin J. Rice
"""Typed C failures with immutable, per-call source details."""

from ._native import LIB, Detail


class StabilityError(Exception):
    """A C status and its caller-owned detail values."""

    def __init__(self, status: int, detail: Detail) -> None:
        """Copy only numeric fields marked valid by the C detail mask."""
        self.status, self.kind = status, int(LIB.rm_stability_error_kind(status))
        self.kind_name = LIB.rm_stability_error_kind_name(status).decode()
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position = (status >> 8) - 1 if status >> 8 else None
        for bit, field in enumerate(
            ("expected", "found", "index", "expected_value", "found_value"),
        ):
            if detail.set & (1 << bit):
                setattr(self, field, getattr(detail, field))
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


# A distinct subclass for every C kind, with the standard Python error category.
InvalidInputError = type("InvalidInputError", (StabilityError, ValueError), {})
NotFiniteError = type("NotFiniteError", (StabilityError, ArithmeticError), {})
NotConvergedError = type("NotConvergedError", (StabilityError, ArithmeticError), {})
NullPointerError = type("NullPointerError", (StabilityError,), {})
PanicError = type("PanicError", (StabilityError,), {})
UnknownError = type("UnknownError", (StabilityError,), {})
ERRORS = (
    InvalidInputError,
    NotFiniteError,
    NotConvergedError,
    NullPointerError,
    PanicError,
    UnknownError,
)


def check(code: int, detail: Detail) -> None:
    """Raise the class of a nonzero C code with this call's detail."""
    if code:
        kind = code & 255
        error = ERRORS[kind - 1] if 1 <= kind <= len(ERRORS) else UnknownError
        raise error(code, detail)
