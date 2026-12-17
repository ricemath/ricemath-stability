\name{euler_stress}
\alias{euler_stress}
\alias{euler_stress_f32}
\title{euler stress}
\description{Calls the C function rm_stability_euler_stress. Use one consistent unit system for all inputs; angles are in radians. The result is an elastic value of mechanics, not a design strength.}
\usage{
euler_stress(e, slenderness)
euler_stress_f32(e, slenderness)
}
\arguments{
\item{e}{numeric, one number.}
\item{slenderness}{numeric, one number.}
}
\value{A number. An error of class \code{ricemath_stability_error} is signalled for input the library rejects.}
