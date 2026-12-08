import {
    Body,
    ClassSerializerInterceptor,
    Controller,
    Delete,
    Get,
    Param,
    Patch,
    Post,
    UnauthorizedException,
    UseInterceptors,
} from '@nestjs/common';
import { BusinessAccessService } from '../../business/services/business.access.service';
import { CommonParamDto } from '../../common/dtos/common.param.dto';
import { OwnershipScope } from '../../common/libraries/ownership.scope';
import { ProcessCommonFind } from '../../common/libraries/process.common.find';
import { AddItemCategoryDto } from '../dtos/add.item.category.dto';
import { ItemCategoryFindDto } from '../dtos/item.category.find.dto';
import { ItemCategoryListFilterDto } from '../dtos/item.category.list.filter.dto';
import { ItemCategoryEntity } from '../entities/item.category.entity';
import { itemCategoryFindConfig } from '../libraries/item.category.find.config';
import { ProcessItemCategoryData } from '../libraries/process.item.category.data';
import { ProcessItemCategoryList } from '../libraries/process.item.category.list';
import { BusinessItemCategoryService } from '../services/business.item.category.service';

@Controller('business/item-categories')
export class BusinessItemCategoryController {
    constructor(
        private readonly businessItemCategoryService: BusinessItemCategoryService,
        private readonly businessAccessService: BusinessAccessService,
    ) {}

    @Post('search')
    async search(@Body() body: ItemCategoryListFilterDto) {
        const business = await this.businessAccessService.validateAccess();

        return new ProcessItemCategoryList(
            OwnershipScope.forBusiness(business),
        ).process(body);
    }

    @Post('find')
    async find(@Body() body: ItemCategoryFindDto) {
        const business = await this.businessAccessService.validateAccess();

        return new ProcessCommonFind(
            ItemCategoryEntity,
            itemCategoryFindConfig(OwnershipScope.forBusiness(business)),
        ).process(body);
    }

    @Post()
    async create(@Body() body: AddItemCategoryDto) {
        const business = await this.businessAccessService.validateAccess();

        return new ProcessItemCategoryData(
            OwnershipScope.forBusiness(business),
        ).process(body);
    }

    @UseInterceptors(ClassSerializerInterceptor)
    @Get(':id')
    async show(@Param() params: CommonParamDto) {
        const business = await this.businessAccessService.validateAccess();

        const record = await ItemCategoryEntity.first(params.id, {
            relations: [],
        });
        if (!OwnershipScope.forBusiness(business).owns(record))
            throw new UnauthorizedException();

        return record;
    }

    @Patch(':id/activate')
    @UseInterceptors(ClassSerializerInterceptor)
    async activate(@Param() params: CommonParamDto) {
        const business = await this.businessAccessService.validateAccess();

        return this.businessItemCategoryService.updateActiveStatus(
            params.id,
            business.id,
            true,
        );
    }

    @Patch(':id/deactivate')
    @UseInterceptors(ClassSerializerInterceptor)
    async deactivate(@Param() params: CommonParamDto) {
        const business = await this.businessAccessService.validateAccess();

        return this.businessItemCategoryService.updateActiveStatus(
            params.id,
            business.id,
            false,
        );
    }

    @UseInterceptors(ClassSerializerInterceptor)
    @Delete(':id')
    async remove(@Param() params: CommonParamDto) {
        const business = await this.businessAccessService.validateAccess();

        const record = await ItemCategoryEntity.first(params.id);
        if (!OwnershipScope.forBusiness(business).owns(record))
            throw new UnauthorizedException();

        return record.softDelete();
    }
}
