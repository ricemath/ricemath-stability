\name{secant_yield_stress}
\alias{secant_yield_stress}
\alias{secant_yield_stress_f32}
\title{secant yield stress}
\description{Calls the C function rm_stability_secant_yield_stress. Use one consistent unit system for all inputs; angles are in radians. The result is an elastic value of mechanics, not a design strength.}
\usage{
secant_yield_stress(yield_stress, e, slenderness, ecc)
secant_yield_stress_f32(yield_stress, e, slenderness, ecc)
}
\arguments{
\item{yield_stress}{numeric, one number.}
\item{e}{numeric, one number.}
\item{slenderness}{numeric, one number.}
\item{ecc}{numeric, one number.}
}
\value{A number. An error of class \code{ricemath_stability_error} is signalled for input the library rejects.}
