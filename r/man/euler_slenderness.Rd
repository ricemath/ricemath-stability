\name{euler_slenderness}
\alias{euler_slenderness}
\alias{euler_slenderness_f32}
\title{euler slenderness}
\description{Calls the C function rm_stability_euler_slenderness. Use one consistent unit system for all inputs; angles are in radians. The result is an elastic value of mechanics, not a design strength.}
\usage{
euler_slenderness(e, stress)
euler_slenderness_f32(e, stress)
}
\arguments{
\item{e}{numeric, one number.}
\item{stress}{numeric, one number.}
}
\value{A number. An error of class \code{ricemath_stability_error} is signalled for input the library rejects.}
