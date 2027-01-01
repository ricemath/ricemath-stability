# Copyright 2026 Kevin J. Rice
from builtins import float as f
from dataclasses import dataclass
from fractions import Fraction
from typing import Any, Protocol, TypeAlias

from ._native import Detail

__version__: str
BACKEND: str

class StabilityError(Exception):
    status: int
    kind: int
    kind_name: str
    name: str
    reason: str
    position: int | None
    expected: int
    found: int
    index: int
    expected_value: f
    found_value: f
    def __init__(self, status: int, detail: Detail) -> None: ...

class InvalidInputError(StabilityError, ValueError): ...
class NotFiniteError(StabilityError, ArithmeticError): ...
class NotConvergedError(StabilityError, ArithmeticError): ...
class NullPointerError(StabilityError): ...
class PanicError(StabilityError): ...
class UnknownError(StabilityError): ...
class LibraryNotFoundError(OSError): ...

@dataclass(frozen=True)
class FoundationResult:
    load: f
    mode: f

@dataclass(frozen=True)
class StabilityFunctions:
    s: f
    c: f

@dataclass(frozen=True)
class PlateResult:
    k: f
    m: f

class Measured(Protocol):
    @property
    def nominal(self) -> f: ...
    @property
    def std_dev(self) -> f: ...

class NearLimitWarning(UserWarning): ...

@dataclass(frozen=True)
class UncertainFoundationResult(FoundationResult):
    load: Any
    mode: Any
    unavailable: dict[str, str]

@dataclass(frozen=True)
class UncertainStabilityFunctions(StabilityFunctions):
    s: Any
    c: Any
    unavailable: dict[str, str]

@dataclass(frozen=True)
class UncertainPlateResult(PlateResult):
    k: Any
    m: Any
    unavailable: dict[str, str]

class Float32(Protocol):
    def __float__(self) -> f: ...

Number: TypeAlias = f | int | Fraction | Float32
