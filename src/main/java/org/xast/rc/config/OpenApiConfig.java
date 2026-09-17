package org.xast.rc.config;

import org.springframework.context.annotation.Bean;
import org.springframework.context.annotation.Configuration;

import io.swagger.v3.oas.models.OpenAPI;
import io.swagger.v3.oas.models.info.Info;

@Configuration
public class OpenApiConfig {

    @Bean
    public OpenAPI rcOpenApi() {
        return new OpenAPI()
            .info(
                new Info()
                    .title("XastGE Resource Center API")
                    .version("v1")
                    .description("REST API for loading/search of game assets")
            );
    }
}
