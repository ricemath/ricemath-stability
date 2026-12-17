\name{secant_max_stress_unequal}
\alias{secant_max_stress_unequal}
\alias{secant_max_stress_unequal_f32}
\title{secant max stress unequal}
\description{Calls the C function rm_stability_secant_max_stress_unequal. Use one consistent unit system for all inputs; angles are in radians. The result is an elastic value of mechanics, not a design strength.}
\usage{
secant_max_stress_unequal(sigma, e, slenderness, ecc_a, ecc_b)
secant_max_stress_unequal_f32(sigma, e, slenderness, ecc_a, ecc_b)
}
\arguments{
\item{sigma}{numeric, one number.}
\item{e}{numeric, one number.}
\item{slenderness}{numeric, one number.}
\item{ecc_a}{numeric, one number.}
\item{ecc_b}{numeric, one number.}
}
\value{A number. An error of class \code{ricemath_stability_error} is signalled for input the library rejects.}
