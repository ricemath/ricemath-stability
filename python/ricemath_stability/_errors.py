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


class InvalidInputError(StabilityError, ValueError):
    """An input violates a core precondition."""


class NotFiniteError(StabilityError, ArithmeticError):
    """A numeric result is not finite."""


class NotConvergedError(StabilityError, ArithmeticError):
    """A root search did not converge."""


class NullPointerError(StabilityError):
    """An output pointer is null."""


class PanicError(StabilityError):
    """The C boundary caught a panic."""


class UnknownError(StabilityError):
    """The core returned an unknown error variant."""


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
