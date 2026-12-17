\name{plate_k_compression_free_edge}
\alias{plate_k_compression_free_edge}
\alias{plate_k_compression_free_edge_f32}
\title{plate k compression free edge}
\description{Calls the C function rm_stability_plate_k_compression_free_edge. Use one consistent unit system for all inputs; angles are in radians. The result is an elastic value of mechanics, not a design strength.}
\usage{
plate_k_compression_free_edge(alpha, nu)
plate_k_compression_free_edge_f32(alpha, nu)
}
\arguments{
\item{alpha}{numeric, one number.}
\item{nu}{numeric, one number.}
}
\value{A number. An error of class \code{ricemath_stability_error} is signalled for input the library rejects.}
