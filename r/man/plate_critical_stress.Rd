\name{plate_critical_stress}
\alias{plate_critical_stress}
\alias{plate_critical_stress_f32}
\title{plate critical stress}
\description{Calls the C function rm_stability_plate_critical_stress. Use one consistent unit system for all inputs; angles are in radians. The result is an elastic value of mechanics, not a design strength.}
\usage{
plate_critical_stress(k, e, nu, t, b)
plate_critical_stress_f32(k, e, nu, t, b)
}
\arguments{
\item{k}{numeric, one number.}
\item{e}{numeric, one number.}
\item{nu}{numeric, one number.}
\item{t}{numeric, one number.}
\item{b}{numeric, one number.}
}
\value{A number. An error of class \code{ricemath_stability_error} is signalled for input the library rejects.}
