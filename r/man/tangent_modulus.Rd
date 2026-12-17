\name{tangent_modulus}
\alias{tangent_modulus}
\alias{tangent_modulus_f32}
\title{tangent modulus}
\description{Calls the C function rm_stability_tangent_modulus. Use one consistent unit system for all inputs; angles are in radians. The result is an elastic value of mechanics, not a design strength.}
\usage{
tangent_modulus(e, sigma_02, n, sigma)
tangent_modulus_f32(e, sigma_02, n, sigma)
}
\arguments{
\item{e}{numeric, one number.}
\item{sigma_02}{numeric, one number.}
\item{n}{numeric, one number.}
\item{sigma}{numeric, one number.}
}
\value{A number. An error of class \code{ricemath_stability_error} is signalled for input the library rejects.}
